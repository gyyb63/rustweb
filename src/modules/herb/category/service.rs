//! 分类业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::interceptors::ApiError;
use crate::herb::herb_category::{entity, repository::CategoryRepository, model::*};
use std::collections::HashMap;

pub struct CategoryService;

impl CategoryService {
    /// 创建分类
    pub async fn create(db: &DatabaseConnection, data: CreateCategoryRequest) -> Result<CategoryResponse, ApiError> {
        // 1. 校验编码唯一性
        if CategoryRepository::find_by_code(db, &data.category_code).await?.is_some() {
            return Err(ApiError::BadRequest("分类编码已存在".to_string()));
        }

        // 2. 校验父分类存在性 (parent_id != 0 时)
        if data.parent_id != 0 {
            let _parent = CategoryRepository::find_by_id(db, data.parent_id).await?
                .ok_or_else(|| ApiError::BadRequest("父分类不存在".to_string()))?;
            
            // 3. 校验层级深度 (最多 4 级)
            let depth = Self::calculate_depth(db, data.parent_id).await?;
            if depth >= 4 {
                return Err(ApiError::BadRequest("分类层级不能超过 4 级".to_string()));
            }
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            category_code: sea_orm::ActiveValue::Set(data.category_code),
            category_name: sea_orm::ActiveValue::Set(data.category_name),
            parent_id: sea_orm::ActiveValue::Set(data.parent_id),
            sort: sea_orm::ActiveValue::Set(data.sort),
            status: sea_orm::ActiveValue::Set(data.status),
            description: sea_orm::ActiveValue::Set(data.description),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建分类失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = CategoryRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新分类
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateCategoryRequest) -> Result<CategoryResponse, ApiError> {
        let model = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("分类不存在".to_string()))?;

        // 校验父分类变更
        if let Some(new_parent_id) = data.parent_id {
            if new_parent_id == id {
                return Err(ApiError::BadRequest("不能将自己设为父分类".to_string()));
            }
            if new_parent_id != 0 {
                // 检查新父分类是否存在
                let _parent = CategoryRepository::find_by_id(db, new_parent_id).await?
                    .ok_or_else(|| ApiError::BadRequest("父分类不存在".to_string()))?;
                
                // 检查是否会形成循环 (新父分类的祖先中不能包含自己)
                if Self::would_create_cycle(db, id, new_parent_id).await? {
                    return Err(ApiError::BadRequest("移动会导致循环引用".to_string()));
                }

                // 检查层级深度
                let depth = Self::calculate_depth(db, new_parent_id).await?;
                if depth >= 4 {
                    return Err(ApiError::BadRequest("分类层级不能超过 4 级".to_string()));
                }
            }
        }

        let mut active: entity::ActiveModel = model.into();
        
        if let Some(v) = data.category_name { active.category_name = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.parent_id { active.parent_id = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.sort { active.sort = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.status { active.status = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.description { active.description = sea_orm::ActiveValue::Set(Some(v)); }
        active.update_time = sea_orm::ActiveValue::Set(chrono::Utc::now());

        active.update(db).await.map_err(|e| {
            tracing::error!("更新分类失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除分类
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("分类不存在".to_string()))?;

        // 检查是否有子分类
        if CategoryRepository::has_children(db, id).await? {
            return Err(ApiError::BadRequest("存在子分类，无法删除".to_string()));
        }

        // TODO: 检查是否被品种引用
        // if CategoryRepository::check_referenced(db, id).await? {
        //     return Err(ApiError::BadRequest("被品种引用，无法删除".to_string()));
        // }

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除分类失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<CategoryResponse, ApiError> {
        let model = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("分类不存在".to_string()))?;

        let children_count = CategoryRepository::find_by_parent_id(db, id).await?.len() as i64;
        let mut resp: CategoryResponse = model.into();
        resp.children_count = children_count;
        Ok(resp)
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: CategoryQueryParams,
    ) -> Result<crate::herb::common::PageResponse<CategoryResponse>, ApiError> {
        let (items, total) = CategoryRepository::find_page(
            db,
            params.page.page,
            params.page.page_size.min(100),
            params.parent_id,
            params.status,
            params.keyword.as_deref(),
        ).await?;

        let mut list = Vec::new();
        for item in items {
            let children_count = CategoryRepository::find_by_parent_id(db, item.id).await?.len() as i64;
            let mut resp: CategoryResponse = item.into();
            resp.children_count = children_count;
            list.push(resp);
        }

        Ok(crate::herb::common::PageResponse::new(list, total, params.page))
    }

    /// 获取全量树形结构 (仅启用状态)
    pub async fn tree(db: &DatabaseConnection) -> Result<Vec<CategoryTreeNode>, ApiError> {
        let all = CategoryRepository::find_all_enabled(db).await?;
        Ok(Self::build_tree(&all, 0))
    }

    /// 获取所有分类选项 (扁平，用于下拉)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<CategoryOptionResponse>, ApiError> {
        let items = CategoryRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }

    /// 更新排序
    pub async fn update_sort(db: &DatabaseConnection, id: i32, sort: i32) -> Result<CategoryResponse, ApiError> {
        let model = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("分类不存在".to_string()))?;
        
        let mut active: entity::ActiveModel = model.into();
        active.sort = sea_orm::ActiveValue::Set(sort);
        active.update_time = sea_orm::ActiveValue::Set(chrono::Utc::now());

        active.update(db).await.map_err(|e| {
            tracing::error!("更新排序失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = CategoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    // ===== 内部辅助方法 =====

    /// 计算指定节点的深度 (根节点深度为 1)
    async fn calculate_depth(db: &DatabaseConnection, mut parent_id: i32) -> Result<u32, sea_orm::DbErr> {
        let mut depth = 1;
        while parent_id != 0 {
            if let Some(parent) = CategoryRepository::find_by_id(db, parent_id).await? {
                depth += 1;
                parent_id = parent.parent_id;
                if depth > 10 { break; } // 防死循环
            } else {
                break;
            }
        }
        Ok(depth)
    }

    /// 检查将 node_id 移动到 new_parent_id 下是否会形成循环
    async fn would_create_cycle(db: &DatabaseConnection, node_id: i32, new_parent_id: i32) -> Result<bool, sea_orm::DbErr> {
        let mut current_id = new_parent_id;
        while current_id != 0 {
            if current_id == node_id {
                return Ok(true);
            }
            if let Some(parent) = CategoryRepository::find_by_id(db, current_id).await? {
                current_id = parent.parent_id;
            } else {
                break;
            }
        }
        Ok(false)
    }

    /// 在内存中构建树形结构
    fn build_tree(all: &[entity::Model], parent_id: i32) -> Vec<CategoryTreeNode> {
        let mut children_map: HashMap<i32, Vec<&entity::Model>> = HashMap::new();
        for item in all {
            children_map.entry(item.parent_id).or_default().push(item);
        }

        fn build_node(
            item: &entity::Model,
            children_map: &HashMap<i32, Vec<&entity::Model>>,
        ) -> CategoryTreeNode {
            let children = children_map.get(&item.id)
                .map(|v| v.iter().map(|c| build_node(c, children_map)).collect())
                .unwrap_or_default();

            CategoryTreeNode {
                id: item.id,
                category_code: item.category_code.clone(),
                category_name: item.category_name.clone(),
                parent_id: item.parent_id,
                sort: item.sort,
                status: item.status,
                description: item.description.clone(),
                create_time: item.create_time.to_rfc3339(),
                update_time: item.update_time.to_rfc3339(),
                children,
            }
        }

        children_map.get(&parent_id)
            .map(|v| v.iter().map(|c| build_node(c, &children_map)).collect())
            .unwrap_or_default()
    }
}