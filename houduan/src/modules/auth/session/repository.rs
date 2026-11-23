//! 数据访问层（Repository）：封装 sys_user_session 账号会话表的读写
//!
//! 登录互斥的核心表：每个 user_id 最多一行会话记录。
//! 新登录通过 `INSERT ... ON DUPLICATE KEY UPDATE` 覆盖旧会话，
//! 实现"后登录踢掉先登录"。

use chrono::{DateTime, Utc};
use sea_orm::{
    sea_query::OnConflict, ActiveValue::NotSet, ActiveValue::Set, ColumnTrait, DatabaseConnection,
    DbErr, EntityTrait, QueryFilter,
};

use super::entity::sys_user_session;

/// 账号会话数据访问仓库
pub struct SessionRepository;

impl SessionRepository {
    /// 写入或覆盖指定用户的会话
    ///
    /// - db: 数据库连接
    /// - user_id: 用户 id（唯一键，冲突时覆盖）
    /// - session_id: 本次登录生成的 UUID
    /// - expire_time: 会话过期时间（按 refresh 令牌有效期计算）
    /// - login_ip: 登录 IP（可为 None）
    /// - user_agent: 客户端标识（可为 None）
    ///
    /// 说明: 使用 ON DUPLICATE KEY UPDATE，即使并发登录也能保证表中只保留最后一个会话。
    pub async fn replace_session(
        db: &DatabaseConnection,
        user_id: i32,
        session_id: &str,
        expire_time: DateTime<Utc>,
        login_ip: Option<String>,
        user_agent: Option<String>,
    ) -> Result<(), DbErr> {
        let active = sys_user_session::ActiveModel {
            id: NotSet,
            user_id: Set(user_id),
            session_id: Set(session_id.to_string()),
            login_time: Set(Utc::now()),
            expire_time: Set(expire_time),
            login_ip: Set(login_ip),
            user_agent: Set(user_agent),
            create_time: NotSet,
            update_time: NotSet,
        };
        sys_user_session::Entity::insert(active)
            .on_conflict(
                OnConflict::column(sys_user_session::Column::UserId)
                    .update_columns([
                        sys_user_session::Column::SessionId,
                        sys_user_session::Column::LoginTime,
                        sys_user_session::Column::ExpireTime,
                        sys_user_session::Column::LoginIp,
                        sys_user_session::Column::UserAgent,
                    ])
                    .to_owned(),
            )
            .exec(db)
            .await?;
        Ok(())
    }

    /// 按用户 id 查询当前会话
    /// - 返回: None 表示该用户没有有效会话记录（未登录或已登出）
    pub async fn find_by_user_id(
        db: &DatabaseConnection,
        user_id: i32,
    ) -> Result<Option<sys_user_session::Model>, DbErr> {
        sys_user_session::Entity::find()
            .filter(sys_user_session::Column::UserId.eq(user_id))
            .one(db)
            .await
    }

    /// 删除指定用户的会话（登出场景）
    pub async fn delete_by_user_id(db: &DatabaseConnection, user_id: i32) -> Result<(), DbErr> {
        sys_user_session::Entity::delete_many()
            .filter(sys_user_session::Column::UserId.eq(user_id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// 仅当用户 id 与会话 ID 同时匹配时才删除会话
    ///
    /// 登出时使用，避免旧设备的登出请求误删后来设备的新会话。
    pub async fn delete_by_user_and_session(
        db: &DatabaseConnection,
        user_id: i32,
        session_id: &str,
    ) -> Result<(), DbErr> {
        sys_user_session::Entity::delete_many()
            .filter(sys_user_session::Column::UserId.eq(user_id))
            .filter(sys_user_session::Column::SessionId.eq(session_id))
            .exec(db)
            .await?;
        Ok(())
    }
}
