//! 批次溯源业务逻辑层
//!
//! 列表以 `inventory` 的批次为视角，`herb_batch` 只提供扩展信息；
//! 未登记扩展记录的批次按默认产地/供应商（NULL）、在库状态展示。

use std::collections::HashMap;

use sea_orm::{DatabaseConnection, TransactionTrait};

use crate::modules::herb::inventory::entity as inventory;
use crate::modules::herb::lookup;
use crate::modules::herb::purchase::repository::PurchaseRepository;
use crate::modules::herb::sale::repository::SaleRepository;
use crate::modules::herb::traceability::entity as batch;
use crate::modules::herb::traceability::model::*;
use crate::modules::herb::traceability::repository::TraceabilityRepository;
use crate::shared::{ApiError, PageResponse};

pub struct TraceabilityService;

/// 一页数据用到的名称映射，批量查询一次后复用
struct NameContext {
    /// 药材 ID -> 名称
    materials: HashMap<i32, String>,
    /// 产地 ID -> 名称
    origins: HashMap<i32, String>,
    /// 供应商 ID -> 名称
    suppliers: HashMap<i32, String>,
}

impl NameContext {
    /// 批量加载名称映射
    async fn load(
        db: &DatabaseConnection,
        material_ids: &[i32],
        origin_ids: &[i32],
        supplier_ids: &[i32],
    ) -> Result<Self, ApiError> {
        Ok(Self {
            materials: lookup::material_name_map(db, material_ids).await?,
            origins: lookup::origin_name_map(db, origin_ids).await?,
            suppliers: lookup::supplier_name_map(db, supplier_ids).await?,
        })
    }
}

/// 质检结果转状态码：0=待检, 1=合格, 2=不合格
fn qc_status(result: &Option<String>) -> i32 {
    match result.as_deref().map(str::trim) {
        Some("合格") => 1,
        Some("不合格") => 2,
        _ => 0,
    }
}

/// 批次身份键
fn batch_key(material_id: i32, batch_no: &str) -> (i32, String) {
    (material_id, batch_no.to_string())
}

impl TraceabilityService {
    /// 查询批次溯源分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: TraceabilityQueryParams,
    ) -> Result<PageResponse<TraceabilityResponse>, ApiError> {
        let material_ids_by_name = match params
            .keyword
            .as_deref()
            .map(str::trim)
            .filter(|keyword| !keyword.is_empty())
        {
            Some(keyword) => lookup::material_ids_by_name(db, keyword).await?,
            None => Vec::new(),
        };

        let (items, total) = TraceabilityRepository::find_inventory_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.material_id,
            &material_ids_by_name,
            params.origin_id,
            params.status,
        )
        .await?;

        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let extensions = TraceabilityRepository::find_extensions_by_material_ids(db, &material_ids).await?;
        let extension_map: HashMap<(i32, String), &batch::Model> = extensions
            .iter()
            .map(|item| (batch_key(item.material_id, &item.batch_no), item))
            .collect();

        let quality_records =
            TraceabilityRepository::find_quality_by_material_ids(db, &material_ids).await?;
        let qc_map: HashMap<(i32, String), i32> = quality_records
            .into_iter()
            .map(|item| (batch_key(item.material_id, &item.batch_no), qc_status(&item.result)))
            .collect();

        let origin_ids: Vec<i32> = extensions
            .iter()
            .filter_map(|item| item.origin_id)
            .collect();
        let supplier_ids: Vec<i32> = extensions
            .iter()
            .filter_map(|item| item.supplier_id)
            .collect();
        let names = NameContext::load(db, &material_ids, &origin_ids, &supplier_ids).await?;

        let list = items
            .iter()
            .map(|item| {
                let key = batch_key(item.material_id, &item.batch_no);
                Self::build_response(
                    item,
                    extension_map.get(&key).copied(),
                    qc_map.get(&key).copied().unwrap_or(0),
                    &names,
                )
            })
            .collect();

        Ok(PageResponse::new(list, total, params.page_params()))
    }

    /// 查询批次溯源详情（基础信息 + 质检 / 采购 / 销售记录）
    pub async fn detail(db: &DatabaseConnection, id: i32) -> Result<TraceabilityDetailResponse, ApiError> {
        let inventory = TraceabilityRepository::find_inventory_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("库存批次不存在".to_string()))?;

        let batch = Self::build_single(db, &inventory).await?;

        let quality_records = TraceabilityRepository::find_quality_by_material_and_batch(
            db,
            inventory.material_id,
            &inventory.batch_no,
        )
        .await?
        .into_iter()
        .map(|item| TraceQualityRecord {
            id: item.id,
            inspection_code: item.inspection_code,
            inspection_item: item.inspection_item,
            result: item.result,
            qualified: item.qualified,
            inspector: item.inspector,
            inspection_date: item
                .inspection_date
                .map(|date| date.format("%Y-%m-%d").to_string()),
            certificate_no: item.certificate_no,
        })
        .collect();

        let purchase_records =
            Self::build_purchase_records(db, inventory.material_id, &inventory.batch_no).await?;
        let sale_records =
            Self::build_sale_records(db, inventory.material_id, &inventory.batch_no).await?;

        Ok(TraceabilityDetailResponse {
            batch,
            quality_records,
            purchase_records,
            sale_records,
        })
    }

    /// 更新（或补录）批次溯源信息
    ///
    /// 扩展记录不存在时按 `(material_id, batch_no)` 自动新建，
    /// 因此可以对任意库存批次补录产地 / 供应商 / 状态。
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdateTraceabilityRequest,
    ) -> Result<TraceabilityResponse, ApiError> {
        if let Some(status) = data.batch_status {
            if !(0..=3).contains(&status) {
                return Err(ApiError::BadRequest("批次状态无效".to_string()));
            }
        }

        let inventory = TraceabilityRepository::find_inventory_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("库存批次不存在".to_string()))?;

        // 逻辑外键仍然要在应用层校验存在性
        if let Some(Some(origin_id)) = data.origin_id {
            let names = lookup::origin_name_map(db, &[origin_id]).await?;
            if !names.contains_key(&origin_id) {
                return Err(ApiError::BadRequest("产地不存在".to_string()));
            }
        }
        if let Some(Some(supplier_id)) = data.supplier_id {
            let names = lookup::supplier_name_map(db, &[supplier_id]).await?;
            if !names.contains_key(&supplier_id) {
                return Err(ApiError::BadRequest("供应商不存在".to_string()));
            }
        }

        let existing = TraceabilityRepository::find_extension_by_pair(
            db,
            inventory.material_id,
            &inventory.batch_no,
        )
        .await?;

        // 读写集中在同一事务内，保证“补录”只有一个批次副本
        let txn = db.begin().await?;
        let now = chrono::Utc::now();
        match existing {
            Some(mut model) => {
                if let Some(origin_id) = data.origin_id {
                    model.origin_id = origin_id;
                }
                if let Some(supplier_id) = data.supplier_id {
                    model.supplier_id = supplier_id;
                }
                if let Some(status) = data.batch_status {
                    model.batch_status = status;
                }
                if let Some(remarks) = data.remarks {
                    model.remarks = Some(remarks);
                }
                model.update_time = now;
                TraceabilityRepository::update_extension(&txn, model).await?;
            }
            None => {
                let model = batch::Model {
                    id: 0,
                    material_id: inventory.material_id,
                    batch_no: inventory.batch_no.clone(),
                    origin_id: data.origin_id.flatten(),
                    supplier_id: data.supplier_id.flatten(),
                    batch_status: data.batch_status.unwrap_or(0),
                    remarks: data.remarks,
                    create_time: now,
                    update_time: now,
                };
                TraceabilityRepository::insert_extension(&txn, model).await?;
            }
        }

        txn.commit().await?;
        Self::build_single(db, &inventory).await
    }

    /// 构建单条批次响应
    async fn build_single(
        db: &DatabaseConnection,
        inventory: &inventory::Model,
    ) -> Result<TraceabilityResponse, ApiError> {
        let extension = TraceabilityRepository::find_extension_by_pair(
            db,
            inventory.material_id,
            &inventory.batch_no,
        )
        .await?;

        let origin_ids: Vec<i32> = extension.iter().filter_map(|item| item.origin_id).collect();
        let supplier_ids: Vec<i32> = extension.iter().filter_map(|item| item.supplier_id).collect();
        let names = NameContext::load(db, &[inventory.material_id], &origin_ids, &supplier_ids).await?;

        let qc_status = TraceabilityRepository::find_quality_by_material_and_batch(
            db,
            inventory.material_id,
            &inventory.batch_no,
        )
        .await?
        .first()
        .map(|item| qc_status(&item.result))
        .unwrap_or(0);

        Ok(Self::build_response(
            inventory,
            extension.as_ref(),
            qc_status,
            &names,
        ))
    }

    /// 将库存 + 扩展 + 名称组装为列表响应
    fn build_response(
        item: &inventory::Model,
        extension: Option<&batch::Model>,
        qc_status: i32,
        names: &NameContext,
    ) -> TraceabilityResponse {
        let origin_id = extension.and_then(|value| value.origin_id);
        let supplier_id = extension.and_then(|value| value.supplier_id);

        TraceabilityResponse {
            id: item.id,
            material_id: item.material_id,
            material_name: names
                .materials
                .get(&item.material_id)
                .cloned()
                .unwrap_or_else(|| format!("药材#{}", item.material_id)),
            batch_no: item.batch_no.clone(),
            origin_id,
            origin_name: origin_id.and_then(|id| names.origins.get(&id).cloned()),
            supplier_id,
            supplier_name: supplier_id.and_then(|id| names.suppliers.get(&id).cloned()),
            batch_status: extension.map(|value| value.batch_status).unwrap_or(0),
            qc_status,
            quantity: item.quantity,
            available_quantity: item.available_quantity,
            unit: item.unit.clone(),
            unit_price: item.unit_price,
            in_date: item.in_date.map(|date| date.format("%Y-%m-%d").to_string()),
            expiry_date: item.expiry_date.map(|date| date.format("%Y-%m-%d").to_string()),
            location: item.location.clone(),
            remarks: extension.and_then(|value| value.remarks.clone()),
            update_time: extension
                .map(|value| value.update_time.to_rfc3339())
                .unwrap_or_else(|| item.update_time.to_rfc3339()),
        }
    }

    /// 构建批次关联的采购记录
    async fn build_purchase_records(
        db: &DatabaseConnection,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Vec<TracePurchaseRecord>, ApiError> {
        let items = PurchaseRepository::find_items_by_material_and_batch(db, material_id, batch_no).await?;
        if items.is_empty() {
            return Ok(Vec::new());
        }

        let order_ids: Vec<i32> = items.iter().map(|item| item.order_id).collect();
        let orders = PurchaseRepository::find_orders_by_ids(db, &order_ids).await?;
        let order_map: HashMap<i32, &crate::modules::herb::purchase::entity::purchase_order::Model> =
            orders.iter().map(|order| (order.id, order)).collect();
        let supplier_ids: Vec<i32> = orders.iter().map(|order| order.supplier_id).collect();
        let supplier_names = lookup::supplier_name_map(db, &supplier_ids).await?;

        Ok(items
            .into_iter()
            .filter_map(|item| {
                let order = order_map.get(&item.order_id)?;
                Some(TracePurchaseRecord {
                    item_id: item.id,
                    order_code: order.order_code.clone(),
                    supplier_name: supplier_names.get(&order.supplier_id).cloned(),
                    purchase_date: order.purchase_date.format("%Y-%m-%d %H:%M:%S").to_string(),
                    quantity: item.quantity,
                    unit: item.unit,
                    unit_price: item.unit_price,
                    total_price: item.total_price,
                    status: order.status,
                })
            })
            .collect())
    }

    /// 构建批次关联的销售记录
    async fn build_sale_records(
        db: &DatabaseConnection,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Vec<TraceSaleRecord>, ApiError> {
        let items = SaleRepository::find_items_by_material_and_batch(db, material_id, batch_no).await?;
        if items.is_empty() {
            return Ok(Vec::new());
        }

        let order_ids: Vec<i32> = items.iter().map(|item| item.order_id).collect();
        let orders = SaleRepository::find_orders_by_ids(db, &order_ids).await?;
        let order_map: HashMap<i32, &crate::modules::herb::sale::entity::sale_order::Model> =
            orders.iter().map(|order| (order.id, order)).collect();
        let customer_ids: Vec<i32> = orders.iter().map(|order| order.customer_id).collect();
        let customer_names = lookup::customer_name_map(db, &customer_ids).await?;

        Ok(items
            .into_iter()
            .filter_map(|item| {
                let order = order_map.get(&item.order_id)?;
                Some(TraceSaleRecord {
                    item_id: item.id,
                    order_code: order.order_code.clone(),
                    customer_name: customer_names.get(&order.customer_id).cloned(),
                    sale_date: order.sale_date.format("%Y-%m-%d %H:%M:%S").to_string(),
                    quantity: item.quantity,
                    unit: item.unit,
                    unit_price: item.unit_price,
                    total_price: item.total_price,
                    status: order.status,
                })
            })
            .collect())
    }
}
