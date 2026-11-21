//! 产地-品种关联数据访问层

use sea_orm::{ColumnTrait, ConnectionTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, PaginatorTrait};
use crate::modules::herb::origin_material::entity::{self, Entity as OriginMaterialEntity};

pub struct OriginMaterialRepository;

impl OriginMaterialRepository {
    /// 根据 ID 查询
    pub async fn find_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<entity::Model>, DbErr> {
        OriginMaterialEntity::find_by_id(id).one(db).await
    }

    /// 检查关联是否已存在
    pub async fn exists(db: &DatabaseConnection, origin_id: i32, material_id: i32) -> Result<bool, DbErr> {
        let count = OriginMaterialEntity::find()
            .filter(entity::Column::OriginId.eq(origin_id))
            .filter(entity::Column::MaterialId.eq(material_id))
            .count(db)
            .await?;
        Ok(count > 0)
    }

    /// 按产地查询关联的品种
    pub async fn find_by_origin(
        db: &DatabaseConnection,
        origin_id: i32,
        page: u64,
        page_size: u64,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let query = OriginMaterialEntity::find()
            .filter(entity::Column::OriginId.eq(origin_id));

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(entity::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 按品种查询关联的产地
    pub async fn find_by_material(
        db: &DatabaseConnection,
        material_id: i32,
        page: u64,
        page_size: u64,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let query = OriginMaterialEntity::find()
            .filter(entity::Column::MaterialId.eq(material_id));

        let total = query.clone().count(db).await?;
        let items = query
            .order_by_asc(entity::Column::Id)
            .offset((page.saturating_sub(1)) * page_size)
            .limit(page_size)
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 统计指定品种下已关联的产地数量
    ///
    /// 用于批量解除前校验：请求中的产地必须全部已关联，避免部分成功。
    pub async fn count_by_material_and_origins(
        db: &impl ConnectionTrait,
        material_id: i32,
        origin_ids: &[i32],
    ) -> Result<u64, DbErr> {
        OriginMaterialEntity::find()
            .filter(entity::Column::MaterialId.eq(material_id))
            .filter(entity::Column::OriginId.is_in(origin_ids.to_vec()))
            .count(db)
            .await
    }

    /// 批量删除指定品种下的一组产地关联
    ///
    /// 过滤条件必须同时包含 `material_id` 与 `origin_id`：
    /// 只按 `origin_id` 删除会误删其他品种的关联数据。
    pub async fn batch_delete_by_material_and_origins(
        db: &impl ConnectionTrait,
        material_id: i32,
        origin_ids: &[i32],
    ) -> Result<u64, DbErr> {
        let result = OriginMaterialEntity::delete_many()
            .filter(entity::Column::MaterialId.eq(material_id))
            .filter(entity::Column::OriginId.is_in(origin_ids.to_vec()))
            .exec(db)
            .await?;
        Ok(result.rows_affected)
    }

    /// 删除指定产地-品种关联
    pub async fn delete_by_origin_material(
        db: &DatabaseConnection,
        origin_id: i32,
        material_id: i32,
    ) -> Result<u64, DbErr> {
        let result = OriginMaterialEntity::delete_many()
            .filter(entity::Column::OriginId.eq(origin_id))
            .filter(entity::Column::MaterialId.eq(material_id))
            .exec(db)
            .await?;
        Ok(result.rows_affected)
    }

    /// 获取品种关联的产地 ID 列表
    pub async fn find_origin_ids_by_material(db: &DatabaseConnection, material_id: i32) -> Result<Vec<i32>, DbErr> {
        let items = OriginMaterialEntity::find()
            .filter(entity::Column::MaterialId.eq(material_id))
            .all(db)
            .await?;
        Ok(items.into_iter().map(|m| m.origin_id).collect())
    }

    /// 获取产地关联的品种 ID 列表
    pub async fn find_material_ids_by_origin(db: &DatabaseConnection, origin_id: i32) -> Result<Vec<i32>, DbErr> {
        let items = OriginMaterialEntity::find()
            .filter(entity::Column::OriginId.eq(origin_id))
            .all(db)
            .await?;
        Ok(items.into_iter().map(|m| m.material_id).collect())
    }
}