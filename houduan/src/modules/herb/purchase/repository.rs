//! 采购数据访问层

use sea_orm::{ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::purchase::entity::{
    purchase_order, purchase_item,
};
use purchase_order::{ActiveModel as OrderActiveModel, Column as OrderColumn, Entity as OrderEntity};
use purchase_item::{ActiveModel as ItemActiveModel, Column as ItemColumn, Entity as ItemEntity};

pub struct PurchaseRepository;

impl PurchaseRepository {
    // ========== 采购订单 (PurchaseOrder) ==========

    /// 根据 ID 查询订单
    ///
    /// 接收 `ConnectionTrait`，既可用于普通连接，也可用于事务。
    pub async fn find_order_by_id(db: &impl ConnectionTrait, id: i32) -> Result<Option<purchase_order::Model>, DbErr> {
        OrderEntity::find_by_id(id).one(db).await
    }

    /// 根据单号查询订单
    pub async fn find_order_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<purchase_order::Model>, DbErr> {
        OrderEntity::find()
            .filter(OrderColumn::OrderCode.eq(code))
            .one(db)
            .await
    }

    /// 分页列表查询订单
    pub async fn find_order_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        supplier_id: Option<i32>,
        status: Option<i32>,
    ) -> Result<(Vec<purchase_order::Model>, u64), DbErr> {
        let mut query = OrderEntity::find();

        if let Some(kw) = keyword {
            query = query.filter(OrderColumn::OrderCode.contains(kw));
        }
        if let Some(sid) = supplier_id {
            query = query.filter(OrderColumn::SupplierId.eq(sid));
        }
        if let Some(st) = status {
            query = query.filter(OrderColumn::Status.eq(st));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_desc(OrderColumn::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 获取订单下的所有明细
    pub async fn find_items_by_order(db: &DatabaseConnection, order_id: i32) -> Result<Vec<purchase_item::Model>, DbErr> {
        ItemEntity::find()
            .filter(ItemColumn::OrderId.eq(order_id))
            .order_by_asc(ItemColumn::Id)
            .all(db)
            .await
    }

    /// 批量获取多个订单的明细，避免列表页逐单查询
    pub async fn find_items_by_order_ids(
        db: &DatabaseConnection,
        order_ids: &[i32],
    ) -> Result<Vec<purchase_item::Model>, DbErr> {
        if order_ids.is_empty() {
            return Ok(Vec::new());
        }

        ItemEntity::find()
            .filter(ItemColumn::OrderId.is_in(order_ids.to_vec()))
            .order_by_asc(ItemColumn::OrderId)
            .order_by_asc(ItemColumn::Id)
            .all(db)
            .await
    }

    /// 按药材 + 批次查询采购明细，供批次溯源使用
    pub async fn find_items_by_material_and_batch(
        db: &DatabaseConnection,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Vec<purchase_item::Model>, DbErr> {
        ItemEntity::find()
            .filter(ItemColumn::MaterialId.eq(material_id))
            .filter(ItemColumn::BatchNo.eq(batch_no))
            .order_by_asc(ItemColumn::Id)
            .all(db)
            .await
    }

    /// 按 ID 批量查询订单
    pub async fn find_orders_by_ids(
        db: &DatabaseConnection,
        ids: &[i32],
    ) -> Result<Vec<purchase_order::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        OrderEntity::find()
            .filter(OrderColumn::Id.is_in(ids.to_vec()))
            .all(db)
            .await
    }

    /// 创建订单并返回插入 ID
    pub async fn insert_order(
        db: &impl ConnectionTrait,
        model: purchase_order::Model,
    ) -> Result<sea_orm::InsertResult<OrderActiveModel>, DbErr> {
        let active: OrderActiveModel = model.into();
        OrderEntity::insert(active).exec(db).await
    }

    /// 创建明细
    pub async fn insert_item(
        db: &impl ConnectionTrait,
        model: purchase_item::Model,
    ) -> Result<sea_orm::InsertResult<ItemActiveModel>, DbErr> {
        let active: ItemActiveModel = model.into();
        ItemEntity::insert(active).exec(db).await
    }

    /// 更新订单
    pub async fn update_order(
        db: &impl ConnectionTrait,
        id: i32,
        model: purchase_order::Model,
    ) -> Result<(), DbErr> {
        let mut active: OrderActiveModel = model.into();
        active.id = sea_orm::ActiveValue::Set(id);
        active.update(db).await?;
        Ok(())
    }

    /// 删除订单及其明细（调用方需放在事务中执行）
    ///
    /// 返回表头实际删除行数，供上层判断订单是否仍然存在。
    pub async fn delete_order(db: &impl ConnectionTrait, id: i32) -> Result<u64, DbErr> {
        ItemEntity::delete_many()
            .filter(ItemColumn::OrderId.eq(id))
            .exec(db)
            .await?;
        let result = OrderEntity::delete_by_id(id).exec(db).await?;
        Ok(result.rows_affected)
    }
}
