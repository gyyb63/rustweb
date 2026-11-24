//! 聊天消息数据访问层

use sea_orm::{
    ColumnTrait, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};

use crate::chat::entity::{self, Entity as ChatEntity};

pub struct ChatRepository;

impl ChatRepository {
    /// 按主键查询消息
    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: i64,
    ) -> Result<Option<entity::Model>, DbErr> {
        ChatEntity::find_by_id(id).one(db).await
    }

    /// 插入消息并返回自增主键
    pub async fn insert(
        db: &DatabaseConnection,
        active: entity::ActiveModel,
    ) -> Result<i64, DbErr> {
        let result = ChatEntity::insert(active).exec(db).await?;
        Ok(result.last_insert_id)
    }

    /// 按房间分页查询（按 id 倒序，最新的在前）
    /// - 返回: (消息列表, 总数)
    pub async fn find_page(
        db: &DatabaseConnection,
        room: &str,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<entity::Model>, u64), DbErr> {
        let total = ChatEntity::find()
            .filter(entity::Column::Room.eq(room))
            .count(db)
            .await?;

        let list = ChatEntity::find()
            .filter(entity::Column::Room.eq(room))
            .order_by_desc(entity::Column::Id)
            .offset(offset)
            .limit(limit)
            .all(db)
            .await?;

        Ok((list, total))
    }
}
