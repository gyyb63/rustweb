//! 产地数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, ExprTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::origin::entity::{self, Entity as OriginEntity};

pub struct OriginRepository;

impl OriginRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        OriginEntity::find_by_id(id).one(db).await
    }

    /// 根据编码查询
    pub async fn find_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<entity::Model>, DbErr> {
        OriginEntity::find()
            .filter(entity::Column::OriginCode.eq(code))
            .one(db)
            .await
    }

    /// 分页列表查询
    pub async fn find_page(
        db: &DatabaseConnection,
        page: u64,
        page_size: u64,
        province: Option<&str>,
        keyword: Option<&str>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = OriginEntity::find();

        if let Some(prov) = province {
            query = query.filter(entity::Column::Province.contains(prov));
        }
        if let Some(kw) = keyword {
            query = query.filter(
                entity::Column::OriginName.contains(kw)
                    .or(entity::Column::OriginCode.contains(kw))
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

    /// 获取全部 (用于下拉选择)
    pub async fn find_all(db: &DatabaseConnection) -> Result<Vec<entity::Model>, DbErr> {
        OriginEntity::find()
            .order_by_asc(entity::Column::Id)
            .all(db)
            .await
    }

    /// 检查是否被品种引用
    pub async fn check_referenced(_db: &DatabaseConnection, _id: i32) -> Result<bool, DbErr> {
        // 这里需要用原生 SQL 或关联查询，暂时返回 false，后续在 service 层处理
        // 实际可用：select count(1) from herb_origin_material where origin_id = ?
        Ok(false)
    }
}