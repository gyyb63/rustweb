//! 聊天消息实体
//!
//! 对应 `chat_messages` 表。主键为 bigint，因此 Rust 侧用 i64。
//! 表间关系均为逻辑外键（user_id -> sys_user.id，
//! session_id -> sys_user_session.session_id），实体中不声明 Relation。

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "chat_messages")]
pub struct Model {
    /// 主键 id（bigint 自增）
    #[sea_orm(primary_key)]
    pub id: i64,
    /// 会话 ID（对应 JWT 的 sid 声明）
    pub session_id: String,
    /// 房间/频道名
    pub room: String,
    /// 发送者用户 id（逻辑外键 -> sys_user.id）
    pub user_id: i32,
    /// 发送者用户名（冗余，便于展示）
    pub username: String,
    /// 消息内容
    pub content: String,
    /// 发送时间
    pub create_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
