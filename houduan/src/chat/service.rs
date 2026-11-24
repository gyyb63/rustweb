//! 聊天室业务逻辑层
//!
//! 职责：房间名/正文校验、消息落库、历史消息分页组装。
//! WebSocket 的广播分发在 `ws.rs`，这里只关心数据本身。

use sea_orm::{ActiveValue::Set, DatabaseConnection};

use crate::shared::jwt::Claims;
use crate::shared::{ApiError, PageParams, PageResponse};

use crate::chat::entity;
use crate::chat::model::ChatMessageResponse;
use crate::chat::repository::ChatRepository;

pub struct ChatService;

impl ChatService {
    /// 消息正文最大字符数
    pub const MAX_CONTENT_LEN: usize = 2000;
    /// 房间名最大字符数
    pub const MAX_ROOM_LEN: usize = 32;
    /// 单页最大条数（与 `PageParams::limit()` 的上限保持一致）
    pub const MAX_PAGE_SIZE: u64 = 100;

    /// 规范化房间名：空值回退 default，去除首尾空白，超长拒绝
    pub fn normalize_room(room: Option<&str>) -> Result<String, ApiError> {
        let room = room.unwrap_or("default").trim();
        let room = if room.is_empty() { "default" } else { room };
        if room.chars().count() > Self::MAX_ROOM_LEN {
            return Err(ApiError::BadRequest("房间名过长".to_string()));
        }
        Ok(room.to_string())
    }

    /// 规范化消息正文：去首尾空白、非空、长度上限
    ///
    /// 抽成纯函数便于单元测试，也让 WebSocket 与后续 HTTP 发送接口共用同一套规则。
    pub fn validate_content(content: &str) -> Result<String, ApiError> {
        let content = content.trim();
        if content.is_empty() {
            return Err(ApiError::BadRequest("消息内容不能为空".to_string()));
        }
        if content.chars().count() > Self::MAX_CONTENT_LEN {
            return Err(ApiError::BadRequest(format!(
                "消息内容不能超过 {} 个字符",
                Self::MAX_CONTENT_LEN
            )));
        }
        Ok(content.to_string())
    }

    /// 保存一条消息并返回响应模型（供 WebSocket 广播）
    /// - claims: 已从 token 解析出的载荷，提供 user_id/username/sid
    pub async fn save_message(
        db: &DatabaseConnection,
        claims: &Claims,
        room: &str,
        content: &str,
    ) -> Result<ChatMessageResponse, ApiError> {
        let content = Self::validate_content(content)?;
        let room = Self::normalize_room(Some(room))?;
        let active = entity::ActiveModel {
            session_id: Set(claims.sid.clone()),
            room: Set(room),
            user_id: Set(claims.sub),
            username: Set(claims.username.clone()),
            content: Set(content),
            create_time: Set(chrono::Utc::now()),
            ..Default::default()
        };

        let id = ChatRepository::insert(db, active).await.map_err(|e| {
            tracing::error!("聊天消息落库失败: {:?}", e);
            ApiError::Internal("消息发送失败".to_string())
        })?;

        let model = ChatRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::Internal("消息保存后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 查询历史消息
    ///
    /// 数据库按 id 倒序取最近一页，再反转成时间正序返回给前端直接渲染。
    pub async fn history(
        db: &DatabaseConnection,
        room: &str,
        page: u64,
        page_size: u64,
    ) -> Result<PageResponse<ChatMessageResponse>, ApiError> {
        let room = Self::normalize_room(Some(room))?;
        if page == 0 {
            return Err(ApiError::BadRequest("页码从 1 开始".to_string()));
        }
        // PageParams::limit() 内部会把 page_size 截断到 100，而 offset() 用的是原值。
        // 这里先把 page_size 收敛到同一上限，避免翻页时 offset 与 limit 不一致导致跳消息。
        let params = PageParams {
            page,
            page_size: page_size.min(Self::MAX_PAGE_SIZE),
        };

        let (mut models, total) = ChatRepository::find_page(db, &room, params.offset(), params.limit()).await?;
        models.reverse();
        let list = models.into_iter().map(ChatMessageResponse::from).collect();

        Ok(PageResponse::new(list, total, params))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_room_defaults_blank_and_trims() {
        assert_eq!(ChatService::normalize_room(None).unwrap(), "default");
        assert_eq!(ChatService::normalize_room(Some("   ")).unwrap(), "default");
        assert_eq!(ChatService::normalize_room(Some("  herb  ")).unwrap(), "herb");
    }

    #[test]
    fn normalize_room_rejects_too_long() {
        let long_room = "房".repeat(ChatService::MAX_ROOM_LEN + 1);
        assert!(matches!(
            ChatService::normalize_room(Some(&long_room)),
            Err(ApiError::BadRequest(_))
        ));
    }

    #[test]
    fn validate_content_rejects_blank_and_too_long() {
        assert!(matches!(
            ChatService::validate_content("   "),
            Err(ApiError::BadRequest(_))
        ));
        let long_content = "字".repeat(ChatService::MAX_CONTENT_LEN + 1);
        assert!(matches!(
            ChatService::validate_content(&long_content),
            Err(ApiError::BadRequest(_))
        ));
    }

    #[test]
    fn validate_content_trims_and_accepts_limit() {
        assert_eq!(ChatService::validate_content("  你好  ").unwrap(), "你好");
        let at_limit = "字".repeat(ChatService::MAX_CONTENT_LEN);
        assert_eq!(ChatService::validate_content(&at_limit).unwrap(), at_limit);
    }
}
