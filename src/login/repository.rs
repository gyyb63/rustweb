// //! 用户数据仓库
//
// use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, ColumnTrait, Set, ActiveModelTrait};
// use crate::login::entity::{Entity as UserEntity, Model as UserModel, ActiveModel as UserActiveModel, Column};
// use crate::login::service::AuthService;
// use crate::login::model::{LoginRequest, RegisterRequest};
//
// pub struct UserRepository;
//
// impl UserRepository {
//     /// 根据用户名查找用户
//     pub async fn find_by_username(db: &DatabaseConnection, username: &str) -> Result<Option<UserModel>, sea_orm::DbErr> {
//         UserEntity::find()
//             .filter(Column::Username.eq(username))
//             .one(db)
//             .await
//     }
//
//     /// 根据邮箱查找用户
//     pub async fn find_by_email(db: &DatabaseConnection, email: &str) -> Result<Option<UserModel>, sea_orm::DbErr> {
//         UserEntity::find()
//             .filter(Column::Email.eq(email))
//             .one(db)
//             .await
//     }
//
//     /// 根据 ID 查找用户
//     pub async fn find_by_id(db: &DatabaseConnection, id: i64) -> Result<Option<UserModel>, sea_orm::DbErr> {
//         UserEntity::find_by_id(id).one(db).await
//     }
//
//     /// 创建新用户
//     pub async fn create(db: &DatabaseConnection, req: &RegisterRequest) -> Result<UserModel, sea_orm::DbErr> {
//         let password_hash = AuthService::hash_password(&req.password)
//             .map_err(|e| sea_orm::DbErr::Custom(e.to_string()))?;
//
//         let now = chrono::Utc::now().into();
//
//         let user = UserActiveModel {
//             username: Set(req.username.clone()),
//             email: Set(req.email.clone()),
//             password_hash: Set(password_hash),
//             created_at: Set(now),
//             updated_at: Set(now),
//             ..Default::default()
//         };
//
//         user.insert(db).await
//     }
//
//     /// 验证用户凭据
//     pub async fn verify_credentials(db: &DatabaseConnection, req: &LoginRequest) -> Result<Option<UserModel>, sea_orm::DbErr> {
//         let user = Self::find_by_username(db, &req.username).await?;
//
//         if let Some(user) = user {
//             let valid = AuthService::verify_password(&req.password, &user.password_hash)
//                 .map_err(|e| sea_orm::DbErr::Custom(e.to_string()))?;
//
//             if valid {
//                 return Ok(Some(user));
//             }
//         }
//
//         Ok(None)
//     }
// }