//! 处方调剂数据访问层

use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};

use crate::modules::herb::prescription::entity::{prescription, prescription_item};
use crate::modules::herb::prescription::entity::prescription::Entity as PrescriptionEntity;
use crate::modules::herb::prescription::entity::prescription_item::Entity as ItemEntity;

pub struct PrescriptionRepository;

impl PrescriptionRepository {
    /// 按 ID 查询处方主表
    pub async fn find_by_id(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<Option<prescription::Model>, DbErr> {
        PrescriptionEntity::find_by_id(id).one(db).await
    }

    /// 查询处方下的全部明细
    pub async fn find_items_by_prescription(
        db: &impl ConnectionTrait,
        prescription_id: i32,
    ) -> Result<Vec<prescription_item::Model>, DbErr> {
        ItemEntity::find()
            .filter(prescription_item::Column::PrescriptionId.eq(prescription_id))
            .order_by_asc(prescription_item::Column::Id)
            .all(db)
            .await
    }

    /// 批量查询多张处方的明细
    pub async fn find_items_by_prescription_ids(
        db: &impl ConnectionTrait,
        ids: &[i32],
    ) -> Result<Vec<prescription_item::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        ItemEntity::find()
            .filter(prescription_item::Column::PrescriptionId.is_in(ids.to_vec()))
            .order_by_asc(prescription_item::Column::PrescriptionId)
            .order_by_asc(prescription_item::Column::Id)
            .all(db)
            .await
    }

    /// 分页查询处方
    pub async fn find_page(
        db: &impl ConnectionTrait,
        page: u64,
        page_size: u64,
        keyword: Option<&str>,
        status: Option<i32>,
    ) -> Result<(Vec<prescription::Model>, u64), DbErr> {
        let mut query = PrescriptionEntity::find();

        if let Some(keyword) = keyword.map(str::trim).filter(|value| !value.is_empty()) {
            query = query.filter(
                Condition::any()
                    .add(prescription::Column::PrescriptionCode.contains(keyword))
                    .add(prescription::Column::PatientName.contains(keyword)),
            );
        }
        if let Some(status) = status {
            query = query.filter(prescription::Column::Status.eq(status));
        }

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_desc(prescription::Column::PrescribedAt)
            .order_by_desc(prescription::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 插入处方主表
    pub async fn insert_header(
        db: &impl ConnectionTrait,
        model: &prescription::Model,
    ) -> Result<i32, DbErr> {
        let active: prescription::ActiveModel = model.clone().into();
        let result = PrescriptionEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 插入处方明细
    pub async fn insert_item(
        db: &impl ConnectionTrait,
        model: &prescription_item::Model,
    ) -> Result<i32, DbErr> {
        let active: prescription_item::ActiveModel = model.clone().into();
        let result = ItemEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 更新处方主表
    pub async fn update_header(
        db: &impl ConnectionTrait,
        model: &prescription::Model,
    ) -> Result<(), DbErr> {
        // From<Model> 生成的字段都是 Unchanged，而 update() 只写 Set 字段；
        // 这里用 reset_all() 把所有字段提升为 Set，否则状态/药师等修改不会落库。
        let active: prescription::ActiveModel = model.clone().into();
        active.reset_all().update(db).await?;
        Ok(())
    }

    /// 删除某处方的全部明细
    pub async fn delete_items_by_prescription(
        db: &impl ConnectionTrait,
        prescription_id: i32,
    ) -> Result<(), DbErr> {
        ItemEntity::delete_many()
            .filter(prescription_item::Column::PrescriptionId.eq(prescription_id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// 删除处方主表
    pub async fn delete_header(
        db: &impl ConnectionTrait,
        id: i32,
    ) -> Result<(), DbErr> {
        PrescriptionEntity::delete_by_id(id).exec(db).await?;
        Ok(())
    }
}
