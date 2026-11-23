//! 库存数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::inventory::entity::{self, Entity as InventoryEntity};

pub struct InventoryRepository;

impl InventoryRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        InventoryEntity::find_by_id(id).one(db).await
    }

    /// 按药材 ID + 批次号查询
    pub async fn find_by_material_and_batch(
        db: &DatabaseConnection,
        material_id: i32,
        batch_no: &str,
    ) -> Result<Option<entity::Model>, DbErr> {
        InventoryEntity::find()
            .filter(entity::Column::MaterialId.eq(material_id))
            .filter(entity::Column::BatchNo.eq(batch_no))
            .one(db)
            .await
    }

    /// 分页列表查询
    pub async fn find_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        material_id: Option<i32>,
        batch_no: Option<&str>,
        status: Option<i32>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = InventoryEntity::find();

        if let Some(mid) = material_id {
            query = query.filter(entity::Column::MaterialId.eq(mid));
        }
        if let Some(bn) = batch_no {
            query = query.filter(entity::Column::BatchNo.contains(bn));
        }
        if let Some(st) = status {
            query = query.filter(entity::Column::Status.eq(st));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_desc(entity::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 获取全部 (用于下拉选择)
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        InventoryEntity::find()
            .order_by_desc(entity::Column::Id)
            .all(db)
            .await
    }
}
