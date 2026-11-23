//! 药方模板数据访问层

use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::modules::herb::decoction::entity::herb_decoction;
use crate::modules::herb::formula::entity::herb_formula;
use crate::modules::herb::formula::entity::herb_formula::Entity as FormulaEntity;
use crate::modules::herb::formula::entity::herb_formula_item;
use crate::modules::herb::formula::entity::herb_formula_item::Entity as ItemEntity;

pub struct FormulaRepository;

impl FormulaRepository {
    /// 按 ID 查询药方主表
    pub async fn find_by_id(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<herb_formula::Model>, DbErr> {
        FormulaEntity::find_by_id(id).one(db).await
    }

    /// 查询药方下的全部明细
    pub async fn find_items_by_formula(
        db: &impl ConnectionTrait,
        formula_id: i32,
    ) -> Result<Vec<herb_formula_item::Model>, DbErr> {
        ItemEntity::find()
            .filter(herb_formula_item::Column::FormulaId.eq(formula_id))
            .order_by_asc(herb_formula_item::Column::SortNo)
            .order_by_asc(herb_formula_item::Column::Id)
            .all(db)
            .await
    }

    /// 批量查询多张药方的明细
    pub async fn find_items_by_formula_ids(
        db: &impl ConnectionTrait,
        ids: &[i32],
    ) -> Result<Vec<herb_formula_item::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        ItemEntity::find()
            .filter(herb_formula_item::Column::FormulaId.is_in(ids.to_vec()))
            .order_by_asc(herb_formula_item::Column::FormulaId)
            .order_by_asc(herb_formula_item::Column::SortNo)
            .order_by_asc(herb_formula_item::Column::Id)
            .all(db)
            .await
    }

    /// 分页查询药方
    pub async fn find_page(
        db: &impl ConnectionTrait,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        status: Option<i32>,
    ) -> Result<(Vec<herb_formula::Model>, u64), DbErr> {
        let mut query = FormulaEntity::find();

        if let Some(keyword) = keyword.map(str::trim).filter(|v| !v.is_empty()) {
            query = query.filter(
                Condition::any()
                    .add(herb_formula::Column::FormulaCode.contains(keyword))
                    .add(herb_formula::Column::FormulaName.contains(keyword))
                    .add(herb_formula::Column::Alias.contains(keyword)),
            );
        }
        if let Some(status) = status {
            query = query.filter(herb_formula::Column::Status.eq(status));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(herb_formula::Column::Status)
            .order_by_desc(herb_formula::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 查询启用状态的药方，用于下拉选项
    pub async fn find_options(
        db: &impl ConnectionTrait,
    ) -> Result<Vec<herb_formula::Model>, DbErr> {
        FormulaEntity::find()
            .filter(herb_formula::Column::Status.eq(0))
            .order_by_asc(herb_formula::Column::Id)
            .all(db)
            .await
    }

    /// 统计引用该药方的熬药记录数（逻辑外键的应用层保障）
    pub async fn count_decoctions_by_formula(
        db: &impl ConnectionTrait,
        formula_id: i32,
    ) -> Result<u64, DbErr> {
        herb_decoction::Entity::find()
            .filter(herb_decoction::Column::FormulaId.eq(formula_id))
            .count(db)
            .await
    }

    /// 插入药方主表
    pub async fn insert_header(
        db: &impl ConnectionTrait,
        model: &herb_formula::Model,
    ) -> Result<i32, DbErr> {
        let active: herb_formula::ActiveModel = model.clone().into();
        let result = FormulaEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 插入药方明细
    pub async fn insert_item(
        db: &impl ConnectionTrait,
        model: &herb_formula_item::Model,
    ) -> Result<i32, DbErr> {
        let active: herb_formula_item::ActiveModel = model.clone().into();
        let result = ItemEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新药方主表
    pub async fn update_header(
        db: &impl ConnectionTrait,
        model: &herb_formula::Model,
    ) -> Result<(), DbErr> {
        // From<Model> 生成的字段都是 Unchanged，而 update() 只写 Set 字段；
        // 这里用 reset_all() 把所有字段提升为 Set，否则状态等修改不会落库。
        let active: herb_formula::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 删除某药方的全部明细
    pub async fn delete_items_by_formula(
        db: &impl ConnectionTrait,
        formula_id: i32,
    ) -> Result<(), DbErr> {
        ItemEntity::delete_many()
            .filter(herb_formula_item::Column::FormulaId.eq(formula_id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// 删除药方主表
    pub async fn delete_header(db: &impl ConnectionTrait, id: i32) -> Result<(), DbErr> {
        FormulaEntity::delete_by_id(id).exec(db).await?;
        Ok(())
    }
}
