//! 品种数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, ExprTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::material::entity::{self, Entity as MaterialEntity};

pub struct MaterialRepository;

impl MaterialRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        MaterialEntity::find_by_id(id).one(db).await
    }

    /// 根据编码查询
    pub async fn find_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<entity::Model>, DbErr> {
        MaterialEntity::find()
            .filter(entity::Column::MaterialCode.eq(code))
            .one(db)
            .await
    }

    /// 分页列表查询
    pub async fn find_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        category_id: Option<i32>,
        status: Option<i32>,
        keyword: Option<&str>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = MaterialEntity::find();

        if let Some(cid) = category_id {
            query = query.filter(entity::Column::CategoryId.eq(cid));
        }
        if let Some(st) = status {
            query = query.filter(entity::Column::Status.eq(st));
        }
        if let Some(kw) = keyword {
            query = query.filter(
                entity::Column::MaterialName.contains(kw)
                    .or(entity::Column::MaterialCode.contains(kw))
            );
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

    /// 获取全部
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        MaterialEntity::find()
            .order_by_asc(entity::Column::Id)
            .all(db)
            .await
    }

    /// 检查是否被关联表引用
    pub async fn check_referenced(_db: &DatabaseConnection, _id: i32) -> Result<bool, DbErr> {
        // TODO: 查询 herb_origin_material
        Ok(false)
    }
}