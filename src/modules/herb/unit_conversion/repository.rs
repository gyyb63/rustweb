//! 单位换算规则数据访问层

use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::modules::herb::unit_conversion::entity::{self, Entity as UnitConversionEntity};

pub struct UnitConversionRepository;

impl UnitConversionRepository {
    /// 按 ID 查询规则
    pub async fn find_by_id(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<entity::Model>, DbErr> {
        UnitConversionEntity::find_by_id(id).one(db).await
    }

    /// 分页查询规则
    pub async fn find_page(
        db: &impl ConnectionTrait,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        material_id: Option<i32>,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let mut query = UnitConversionEntity::find();

        if let Some(keyword) = keyword.map(str::trim).filter(|v| !v.is_empty()) {
            query = query.filter(
                Condition::any()
                    .add(entity::Column::FromUnit.contains(keyword))
                    .add(entity::Column::ToUnit.contains(keyword)),
            );
        }
        if let Some(material_id) = material_id {
            query = query.filter(entity::Column::MaterialId.eq(material_id));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(entity::Column::MaterialId)
            .order_by_asc(entity::Column::FromUnit)
            .order_by_asc(entity::Column::ToUnit)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 加载换算规则：全局规则 + 指定药材的专用规则
    ///
    /// 只取这些规则即可完成任意“药材单位 -> 库存单位”的换算，避免全表扫描。
    pub async fn find_applicable(
        db: &impl ConnectionTrait,
        material_ids: &[i32],
    ) -> Result<Vec<entity::Model>, DbErr> {
        let mut ids = vec![0];
        ids.extend_from_slice(material_ids);
        ids.sort_unstable();
        ids.dedup();

        UnitConversionEntity::find()
            .filter(entity::Column::MaterialId.is_in(ids))
            .order_by_asc(entity::Column::MaterialId)
            .all(db)
            .await
    }

    /// 插入规则
    pub async fn insert(db: &impl ConnectionTrait, model: &entity::Model) -> Result<i32, DbErr> {
        let active: entity::ActiveModel = model.clone().into();
        let result = UnitConversionEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新规则
    pub async fn update(db: &impl ConnectionTrait, model: &entity::Model) -> Result<(), DbErr> {
        let active: entity::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 删除规则
    pub async fn delete(db: &impl ConnectionTrait, id: i32) -> Result<(), DbErr> {
        UnitConversionEntity::delete_by_id(id).exec(db).await?;
        Ok(())
    }
}
