//! WebSocket 实时消息循环
//!
//! 单个连接的生命周期：
//! 1. 订阅进程内广播总线；
//! 2. 循环等待「客户端消息」「总线事件」「定时会话检查」三个来源；
//! 3. 收到客户端消息 → 落库 → 序列化后发布到总线（同房间的所有连接都会收到）；
//! 4. 收到总线事件 → 过滤房间 → 写回本连接；
//! 5. 每次发消息及每 30 秒重新校验 token，登出/被挤下线后及时关闭连接。
//!
//! 消息持久化由 `service::ChatService` 完成，本文件只负责收发与分发。

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::broadcast;

use crate::middleware::verify_access_token;
use crate::shared::jwt::Claims;
use crate::shared::{ApiError, AppState, ChatEvent};

use crate::chat::model::ClientMessage;
use crate::chat::service::ChatService;

/// 会话检查间隔（秒）
const SESSION_CHECK_SECS: u64 = 30;

/// 构造错误帧：浏览器 WebSocket 看不到 HTTP 响应体，只能通过消息告知失败原因
fn error_frame(error: &ApiError) -> Message {
    let reason = if matches!(error, ApiError::SessionConflict(_)) {
        "session-conflict"
    } else {
        ""
    };
    let payload = serde_json::json!({
        "type": "error",
        "code": error.code(),
        "msg": error.msg(),
        "reason": reason,
    });
    Message::Text(payload.to_string().into())
}

/// 驱动一个 WebSocket 连接直到关闭
///
/// - token: 握手时使用的 access token 原串，用于长连接期间的重复校验
pub async fn run_socket(
    socket: WebSocket,
    state: AppState,
    claims: Claims,
    room: String,
    token: String,
) {
    // split 后读写两端互不冲突，可以在同一个 select! 中分别借用
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.chat_hub.subscribe();

    // 定时器第一次 tick 立即完成，先消耗掉，避免刚握手就重复查库
    let mut session_check = tokio::time::interval(Duration::from_secs(SESSION_CHECK_SECS));
    session_check.tick().await;

    loop {
        tokio::select! {
            // 客户端发来消息
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        // 长连接期间令牌可能已注销/被挤下线，发消息前重新校验
                        if let Err(e) = verify_access_token(&state, &token).await {
                            tracing::info!(user_id = claims.sub, "会话失效，关闭聊天连接: {}", e.msg());
                            let _ = sender.send(error_frame(&e)).await;
                            let _ = sender.send(Message::Close(None)).await;
                            break;
                        }

                        let request = match serde_json::from_str::<ClientMessage>(text.as_str()) {
                            Ok(v) => v,
                            Err(_) => {
                                let hint = serde_json::json!({
                                    "type": "error",
                                    "code": 400,
                                    "msg": "消息格式错误",
                                }).to_string();
                                if sender.send(Message::Text(hint.into())).await.is_err() {
                                    break;
                                }
                                continue;
                            }
                        };

                        match ChatService::save_message(&state.db, &claims, &room, &request.content).await {
                            Ok(saved) => {
                                match serde_json::to_string(&saved) {
                                    Ok(payload) => {
                                        let _ = state.chat_hub.publish(ChatEvent {
                                            room: room.clone(),
                                            payload,
                                        });
                                    }
                                    Err(e) => tracing::error!("聊天消息序列化失败: {:?}", e),
                                }
                            }
                            Err(e) => {
                                // 校验错误单独回给发送者，不广播给房间其他人
                                if sender.send(error_frame(&e)).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(e)) => {
                        tracing::debug!("WebSocket 读取失败: {:?}", e);
                        break;
                    }
                }
            }

            // 总线广播消息（只转发同房间）
            event = rx.recv() => {
                match event {
                    Ok(ChatEvent { room: event_room, payload }) if event_room == room => {
                        if sender.send(Message::Text(payload.into())).await.is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("聊天广播积压，连接跳过 {} 条消息", n);
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }

            // 定时会话检查：即使客户端一直不发言，也能及时发现被踢下线/令牌过期
            _ = session_check.tick() => {
                if let Err(e) = verify_access_token(&state, &token).await {
                    tracing::info!(user_id = claims.sub, "定时检查发现会话失效，关闭聊天连接: {}", e.msg());
                    let _ = sender.send(error_frame(&e)).await;
                    let _ = sender.send(Message::Close(None)).await;
                    break;
                }
            }
        }
    }

    tracing::info!(user_id = claims.sub, room = %room, "WebSocket 连接关闭");
}
