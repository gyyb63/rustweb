//! 供应商数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, ExprTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::supplier::entity::{self, Entity as SupplierEntity};

pub struct SupplierRepository;

impl SupplierRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        SupplierEntity::find_by_id(id).one(db).await
    }

    /// 根据编码查询
    pub async fn find_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<entity::Model>, DbErr> {
        SupplierEntity::find()
            .filter(entity::Column::SupplierCode.eq(code))
            .one(db)
            .await
    }

    /// 分页列表查询
    pub async fn find_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        status: Option<i32>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = SupplierEntity::find();

        if let Some(kw) = keyword {
            query = query.filter(
                entity::Column::SupplierName.contains(kw)
                    .or(entity::Column::SupplierCode.contains(kw))
            );
        }
        if let Some(st) = status {
            query = query.filter(entity::Column::Status.eq(st));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(entity::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 获取全部 (用于下拉选择)
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        SupplierEntity::find()
            .order_by_asc(entity::Column::Id)
            .all(db)
            .await
    }
}
