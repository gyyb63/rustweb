//! 熬药记录数据访问层
//!
//! 扣库相关查询全部在同一事务内执行；可用批次查询带 `FOR UPDATE` 排他锁，
//! 防止并发确认时超扣库存。

use rust_decimal::Decimal;
use sea_orm::sea_query::{NullOrdering, Order};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::modules::herb::decoction::entity::herb_decoction::Entity as DecoctionEntity;
use crate::modules::herb::decoction::entity::herb_decoction_deduction::Entity as DeductionEntity;
use crate::modules::herb::decoction::entity::herb_decoction_item::Entity as ItemEntity;
use crate::modules::herb::decoction::entity::{
    herb_decoction, herb_decoction_deduction, herb_decoction_item,
};
use crate::modules::herb::inventory::entity as inventory;

pub struct DecoctionRepository;

impl DecoctionRepository {
    /// 按 ID 查询熬药主表
    pub async fn find_by_id(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<herb_decoction::Model>, DbErr> {
        DecoctionEntity::find_by_id(id).one(db).await
    }

    /// 分页查询熬药记录
    pub async fn find_page(
        db: &impl ConnectionTrait,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        status: Option<i32>,
        formula_id: Option<i32>,
    ) -> Result<(Vec<herb_decoction::Model>, u64), DbErr> {
        let mut query = DecoctionEntity::find();

        if let Some(keyword) = keyword.map(str::trim).filter(|v| !v.is_empty()) {
            query = query.filter(
                Condition::any()
                    .add(herb_decoction::Column::DecoctionCode.contains(keyword))
                    .add(herb_decoction::Column::FormulaName.contains(keyword))
                    .add(herb_decoction::Column::Operator.contains(keyword)),
            );
        }
        if let Some(status) = status {
            query = query.filter(herb_decoction::Column::Status.eq(status));
        }
        if let Some(formula_id) = formula_id {
            query = query.filter(herb_decoction::Column::FormulaId.eq(formula_id));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_desc(herb_decoction::Column::CreateTime)
            .order_by_desc(herb_decoction::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 查询若干熬药记录的明细快照
    pub async fn find_items_by_decoction_ids(
        db: &impl ConnectionTrait,
        ids: &[i32],
    ) -> Result<Vec<herb_decoction_item::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        ItemEntity::find()
            .filter(herb_decoction_item::Column::DecoctionId.is_in(ids.to_vec()))
            .order_by_asc(herb_decoction_item::Column::DecoctionId)
            .order_by_asc(herb_decoction_item::Column::SortNo)
            .order_by_asc(herb_decoction_item::Column::Id)
            .all(db)
            .await
    }

    /// 查询单张熬药记录的明细快照
    pub async fn find_items_by_decoction(
        db: &impl ConnectionTrait,
        decoction_id: i32,
    ) -> Result<Vec<herb_decoction_item::Model>, DbErr> {
        ItemEntity::find()
            .filter(herb_decoction_item::Column::DecoctionId.eq(decoction_id))
            .order_by_asc(herb_decoction_item::Column::SortNo)
            .order_by_asc(herb_decoction_item::Column::Id)
            .all(db)
            .await
    }

    /// 查询若干熬药记录的扣库明细
    pub async fn find_deductions_by_decoction_ids(
        db: &impl ConnectionTrait,
        ids: &[i32],
    ) -> Result<Vec<herb_decoction_deduction::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        DeductionEntity::find()
            .filter(herb_decoction_deduction::Column::DecoctionId.is_in(ids.to_vec()))
            .order_by_asc(herb_decoction_deduction::Column::Id)
            .all(db)
            .await
    }

    /// 查询单张熬药记录的扣库明细
    pub async fn find_deductions_by_decoction(
        db: &impl ConnectionTrait,
        decoction_id: i32,
    ) -> Result<Vec<herb_decoction_deduction::Model>, DbErr> {
        DeductionEntity::find()
            .filter(herb_decoction_deduction::Column::DecoctionId.eq(decoction_id))
            .order_by_asc(herb_decoction_deduction::Column::Id)
            .all(db)
            .await
    }

    /// 查询某药材可用批次，按“有效期最早 -> 入库日期最早”排序并加排他锁
    ///
    /// 必须在事务内调用；`FOR UPDATE` 锁定所有匹配行，避免并发确认超扣。
    pub async fn find_available_batches(
        db: &impl ConnectionTrait,
        material_id: i32,
    ) -> Result<Vec<inventory::Model>, DbErr> {
        inventory::Entity::find()
            .filter(inventory::Column::MaterialId.eq(material_id))
            .filter(inventory::Column::AvailableQuantity.gt(Decimal::ZERO))
            .order_by_with_nulls(
                inventory::Column::ExpiryDate,
                Order::Asc,
                NullOrdering::Last,
            )
            .order_by_with_nulls(inventory::Column::InDate, Order::Asc, NullOrdering::Last)
            .order_by_asc(inventory::Column::Id)
            .lock_exclusive()
            .all(db)
            .await
    }

    /// 扣减库存数量与可用数量
    ///
    /// `From<Model>` 产生 Unchanged 字段，必须 `reset_all()` 才会写回。
    pub async fn deduct_inventory(
        db: &impl ConnectionTrait,
        model: &inventory::Model,
    ) -> Result<(), DbErr> {
        let active: inventory::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 插入熬药主表
    pub async fn insert_header(
        db: &impl ConnectionTrait,
        model: &herb_decoction::Model,
    ) -> Result<i32, DbErr> {
        let active: herb_decoction::ActiveModel = model.clone().into();
        let result = DecoctionEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 插入熬药明细快照
    pub async fn insert_item(
        db: &impl ConnectionTrait,
        model: &herb_decoction_item::Model,
    ) -> Result<i32, DbErr> {
        let active: herb_decoction_item::ActiveModel = model.clone().into();
        let result = ItemEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新熬药明细快照（份数变化后重算总剂量）
    pub async fn update_item(
        db: &impl ConnectionTrait,
        model: &herb_decoction_item::Model,
    ) -> Result<(), DbErr> {
        let active: herb_decoction_item::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 插入扣库明细
    pub async fn insert_deduction(
        db: &impl ConnectionTrait,
        model: &herb_decoction_deduction::Model,
    ) -> Result<i32, DbErr> {
        let active: herb_decoction_deduction::ActiveModel = model.clone().into();
        let result = DeductionEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新熬药主表
    pub async fn update_header(
        db: &impl ConnectionTrait,
        model: &herb_decoction::Model,
    ) -> Result<(), DbErr> {
        let active: herb_decoction::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 删除某熬药记录的明细快照
    pub async fn delete_items_by_decoction(
        db: &impl ConnectionTrait,
        decoction_id: i32,
    ) -> Result<(), DbErr> {
        ItemEntity::delete_many()
            .filter(herb_decoction_item::Column::DecoctionId.eq(decoction_id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// 删除某熬药记录的扣库明细
    pub async fn delete_deductions_by_decoction(
        db: &impl ConnectionTrait,
        decoction_id: i32,
    ) -> Result<(), DbErr> {
        DeductionEntity::delete_many()
            .filter(herb_decoction_deduction::Column::DecoctionId.eq(decoction_id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// 删除熬药主表
    pub async fn delete_header(db: &impl ConnectionTrait, id: i32) -> Result<(), DbErr> {
        DecoctionEntity::delete_by_id(id).exec(db).await?;
        Ok(())
    }
}
