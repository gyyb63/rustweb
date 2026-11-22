//! 批次溯源数据访问层

use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::modules::herb::inventory::entity::{self as inventory, Entity as InventoryEntity};
use crate::modules::herb::quality::entity::{self as quality, Entity as QualityEntity};
use crate::modules::herb::traceability::entity::{self as batch, Entity as BatchEntity};

pub struct TraceabilityRepository;

impl TraceabilityRepository {
    /// 根据库存 ID 查询库存记录
    pub async fn find_inventory_by_id(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<inventory::Model>, DbErr> {
        InventoryEntity::find_by_id(id).one(db).await
    }

    /// 根据药材 + 批次查询溯源扩展记录
    pub async fn find_extension_by_pair(
        db: &impl ConnectionTrait,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Option<batch::Model>, DbErr> {
        BatchEntity::find()
            .filter(batch::Column::MaterialId.eq(material_id))
            .filter(batch::Column::BatchNo.eq(batch_no))
            .one(db)
            .await
    }

    /// 查询全部溯源扩展记录（数据量小，筛选时在内存中配对）
    pub async fn find_all_extensions(db: &impl ConnectionTrait) -> Result<Vec<batch::Model>, DbErr> {
        BatchEntity::find()
            .order_by_asc(batch::Column::Id)
            .all(db)
            .await
    }

    /// 按药材 ID 批量查询溯源扩展记录
    pub async fn find_extensions_by_material_ids(
        db: &impl ConnectionTrait,
        material_ids: &[i32],
    ) -> Result<Vec<batch::Model>, DbErr> {
        if material_ids.is_empty() {
            return Ok(Vec::new());
        }

        BatchEntity::find()
            .filter(batch::Column::MaterialId.is_in(material_ids.to_vec()))
            .all(db)
            .await
    }

    /// 按药材 ID 批量查询质检记录（按 ID 倒序，便于取最新一条）
    pub async fn find_quality_by_material_ids(
        db: &impl ConnectionTrait,
        material_ids: &[i32],
    ) -> Result<Vec<quality::Model>, DbErr> {
        if material_ids.is_empty() {
            return Ok(Vec::new());
        }

        QualityEntity::find()
            .filter(quality::Column::MaterialId.is_in(material_ids.to_vec()))
            .order_by_desc(quality::Column::Id)
            .all(db)
            .await
    }

    /// 查询某药材某批次的全部质检记录
    pub async fn find_quality_by_material_and_batch(
        db: &impl ConnectionTrait,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Vec<quality::Model>, DbErr> {
        QualityEntity::find()
            .filter(quality::Column::MaterialId.eq(material_id))
            .filter(quality::Column::BatchNo.eq(batch_no))
            .order_by_desc(quality::Column::Id)
            .all(db)
            .await
    }

    /// 新增溯源扩展记录
    pub async fn insert_extension(
        db: &impl ConnectionTrait,
        model: batch::Model,
    ) -> Result<i32, DbErr> {
        let mut active: batch::ActiveModel = model.into();
        // 自增主键交给数据库生成，避免把 Model 的占位 id=0 写进去
        active.id = sea_orm::ActiveValue::NotSet;
        let result = BatchEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新溯源扩展记录
    pub async fn update_extension(
        db: &impl ConnectionTrait,
        model: batch::Model,
    ) -> Result<(), DbErr> {
        // From<Model> 生成的字段都是 Unchanged，而 update() 只写 Set 字段；
        // 这里用 reset_all() 把所有字段提升为 Set，否则补录信息不会落库。
        let active: batch::ActiveModel = model.into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 分页查询库存批次
    ///
    /// 产地 / 状态筛选依赖 `herb_batch`，先算出满足条件的 `(material_id, batch_no)`，
    /// 再转换成库存表的组合条件；未登记扩展记录的库存默认视为“在库”。
    #[allow(clippy::too_many_arguments)]
    pub async fn find_inventory_page(
        db: &impl ConnectionTrait,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        material_id: Option<i32>,
        material_ids_by_name: &[i32],
        origin_id: Option<i32>,
        status: Option<i32>,
    ) -> Result<(Vec<inventory::Model>, u64), DbErr> {
        let extensions = Self::find_all_extensions(db).await?;
        let registered_pairs: Vec<(i32, String)> = extensions
            .iter()
            .map(|item| (item.material_id, item.batch_no.clone()))
            .collect();

        // None 表示未施加扩展条件；Some 表示只返回这些批次
        let mut pairs: Option<Vec<(i32, String)>> = None;
        // 未登记扩展记录的库存视为“在库”，筛选在库时需要包含
        let mut include_unregistered = false;

        if let Some(origin_id) = origin_id {
            pairs = Some(
                extensions
                    .iter()
                    .filter(|item| item.origin_id == Some(origin_id))
                    .map(|item| (item.material_id, item.batch_no.clone()))
                    .collect(),
            );
        }

        if let Some(status) = status {
            let status_pairs: Vec<(i32, String)> = extensions
                .iter()
                .filter(|item| item.batch_status == status)
                .map(|item| (item.material_id, item.batch_no.clone()))
                .collect();

            if status == 0 {
                // 只有在未指定产地时，“未登记”才可能进入结果
                include_unregistered = origin_id.is_none();
            }

            pairs = Some(match pairs {
                Some(existing) => existing
                    .into_iter()
                    .filter(|pair| status_pairs.contains(pair))
                    .collect(),
                None => status_pairs,
            });
        }

        let mut query = InventoryEntity::find();

        if let Some(material_id) = material_id {
            query = query.filter(inventory::Column::MaterialId.eq(material_id));
        }

        if let Some(keyword) = keyword.map(str::trim).filter(|value| !value.is_empty()) {
            let mut condition =
                Condition::any().add(inventory::Column::BatchNo.contains(keyword));
            if !material_ids_by_name.is_empty() {
                condition = condition
                    .add(inventory::Column::MaterialId.is_in(material_ids_by_name.to_vec()));
            }
            query = query.filter(condition);
        }

        if let Some(pairs) = pairs {
            if pairs.is_empty() && !include_unregistered {
                return Ok((Vec::new(), 0));
            }

            let condition = match (pairs.is_empty(), include_unregistered, registered_pairs.is_empty()) {
                (true, true, false) => not_pair_condition(&registered_pairs),
                // 没有任何扩展记录且只看在库：返回全部库存，不加筛选
                (true, true, true) => Condition::all(),
                (true, false, _) => return Ok((Vec::new(), 0)),
                (false, true, _) => Condition::any()
                    .add(pair_condition(&pairs))
                    .add(not_pair_condition(&registered_pairs)),
                (false, false, _) => pair_condition(&pairs),
            };

            if !condition.is_empty() {
                query = query.filter(condition);
            }
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(inventory::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }
}

/// 组合多个 `(material_id, batch_no)` 批次条件（任一命中）
fn pair_condition(pairs: &[(i32, String)]) -> Condition {
    let mut condition = Condition::any();
    for (material_id, batch_no) in pairs {
        condition = condition.add(
            Condition::all()
                .add(inventory::Column::MaterialId.eq(*material_id))
                .add(inventory::Column::BatchNo.eq(batch_no.clone())),
        );
    }
    condition
}

/// 排除多个批次组合
fn not_pair_condition(pairs: &[(i32, String)]) -> Condition {
    Condition::all().add(pair_condition(pairs)).not()
}
