//! 分类数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, ExprTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::category::entity::{self, Entity as CategoryEntity};

pub struct CategoryRepository;

impl CategoryRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        CategoryEntity::find_by_id(id).one(db).await
    }

    /// 根据编码查询
    pub async fn find_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<entity::Model>, DbErr> {
        CategoryEntity::find()
            .filter(entity::Column::CategoryCode.eq(code))
            .one(db)
            .await
    }

    /// 根据父 ID 查询子分类
    pub async fn find_by_parent_id(db: &DatabaseConnection, parent_id: i32) -> Result<Vec<entity::Model>, DbErr> {
        CategoryEntity::find()
            .filter(entity::Column::ParentId.eq(parent_id))
            .order_by_asc(entity::Column::Sort)
            .all(db)
            .await
    }

    /// 检查是否有子分类
    pub async fn has_children(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
        let count = CategoryEntity::find()
            .filter(entity::Column::ParentId.eq(id))
            .count(db)
            .await?;
        Ok(count > 0)
    }

    /// 分页列表查询
    pub async fn find_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        parent_id: Option<i32>,
        status: Option<i32>,
        keyword: Option<&str>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = CategoryEntity::find();

        if let Some(pid) = parent_id {
            query = query.filter(entity::Column::ParentId.eq(pid));
        }
        if let Some(st) = status {
            query = query.filter(entity::Column::Status.eq(st));
        }
        if let Some(kw) = keyword {
            query = query.filter(
                entity::Column::CategoryName.contains(kw)
                    .or(entity::Column::CategoryCode.contains(kw))
            );
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(entity::Column::Sort)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 获取全部 (用于构建树)
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        CategoryEntity::find()
            .order_by_asc(entity::Column::Sort)
            .all(db)
            .await
    }

    /// 获取所有启用的分类 (构建树用)
    pub async fn find_all_enabled(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        CategoryEntity::find()
            .filter(entity::Column::Status.eq(0))
            .order_by_asc(entity::Column::Sort)
            .all(db)
            .await
    }

    /// 检查是否被品种引用
    pub async fn check_referenced(_db: &DatabaseConnection, _id: i32) -> Result<bool, DbErr> {
        // TODO: 用原生 SQL 查询 herb_material 是否引用该 category_id
        Ok(false)
    }
}