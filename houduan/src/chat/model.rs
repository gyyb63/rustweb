//! 聊天室 DTO
//!
//! 分为三类：
//! - `ChatMessageResponse`：广播帧与历史列表的统一消息形状；
//! - `ClientMessage`：WebSocket 客户端发来的消息体；
//! - `HistoryQuery` / `WsQuery`：HTTP 查询参数（分页参数必须平铺，不用 flatten）。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size};

/// 默认房间名
pub fn default_room() -> String {
    "default".to_string()
}

/// 聊天消息响应（同时作为 WebSocket 广播帧）
#[derive(Clone, Debug, Serialize)]
pub struct ChatMessageResponse {
    /// 消息 id
    pub id: i64,
    /// 房间名
    pub room: String,
    /// 发送者用户 id
    pub user_id: i32,
    /// 发送者用户名
    pub username: String,
    /// 消息内容
    pub content: String,
    /// 发送时间（RFC3339）
    pub create_time: DateTime<Utc>,
}

impl From<crate::chat::entity::Model> for ChatMessageResponse {
    fn from(model: crate::chat::entity::Model) -> Self {
        Self {
            id: model.id,
            room: model.room,
            user_id: model.user_id,
            username: model.username,
            content: model.content,
            create_time: model.create_time,
        }
    }
}

/// WebSocket 客户端消息体：`{"content":"你好"}`
#[derive(Debug, Deserialize)]
pub struct ClientMessage {
    /// 消息正文
    pub content: String,
}

/// GET /chat/history 查询参数
#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    /// 房间名（默认 default）
    #[serde(default = "default_room")]
    pub room: String,
    /// 页码（从 1 开始）
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数（最大 100）
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

/// GET /chat/ws 握手参数
///
/// 浏览器 WebSocket 无法自定义 Authorization 头，
/// 因此 access token 通过 query 参数传递，握手时按与 HTTP 中间件相同的规则校验。
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// access token
    pub token: String,
    /// 房间名（默认 default）
    #[serde(default = "default_room")]
    pub room: String,
}
