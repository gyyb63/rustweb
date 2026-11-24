//! 聊天室 HTTP 处理器

use axum::{
    extract::{Query, State, WebSocketUpgrade},
    response::Response,
    Extension,
};

use crate::middleware::{verify_access_token, AuthUser};
use crate::shared::{ApiError, AppState, PageResponse, Rapi};

use crate::chat::model::{ChatMessageResponse, HistoryQuery, WsQuery};
use crate::chat::service::ChatService;
use crate::chat::ws;

/// GET /chat/history - 查询历史消息（需登录）
///
/// 查询参数平铺：room / page / page_size，均带默认值。
pub async fn history(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(query): Query<HistoryQuery>,
) -> Result<Rapi<PageResponse<ChatMessageResponse>>, ApiError> {
    let data = ChatService::history(&state.db, &query.room, query.page, query.page_size).await?;
    Ok(Rapi::chenggon(data))
}

/// GET /chat/ws - WebSocket 握手（需 token 查询参数）
///
/// 浏览器 WebSocket 不能设置 Authorization 头，因此这里不挂 `auth_middleware`，
/// 而是在握手阶段调用与中间件相同的 `verify_access_token` 校验令牌与会话互斥；
/// 连接建立后仍会在每次发消息及定时检查中重复校验。
pub async fn ws_handler(
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let claims = verify_access_token(&state, &query.token).await?;
    let room = ChatService::normalize_room(Some(&query.room))?;

    let token = query.token.clone();
    Ok(ws.on_upgrade(move |socket| ws::run_socket(socket, state, claims, room, token)))
}
