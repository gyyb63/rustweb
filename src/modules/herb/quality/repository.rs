//! 质量检验数据访问层

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::quality::entity::{self, Entity as QualityEntity};

pub struct QualityRepository;

impl QualityRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        QualityEntity::find_by_id(id).one(db).await
    }

    /// 根据单号查询
    pub async fn find_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<entity::Model>, DbErr> {
        QualityEntity::find()
            .filter(entity::Column::InspectionCode.eq(code))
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
        qualified: Option<i32>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = QualityEntity::find();

        if let Some(mid) = material_id {
            query = query.filter(entity::Column::MaterialId.eq(mid));
        }
        if let Some(bn) = batch_no {
            query = query.filter(entity::Column::BatchNo.contains(bn));
        }
        if let Some(q) = qualified {
            query = query.filter(entity::Column::Qualified.eq(q));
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
        QualityEntity::find()
            .order_by_desc(entity::Column::Id)
            .all(db)
            .await
    }
}
