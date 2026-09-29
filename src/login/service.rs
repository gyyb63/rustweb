// //! 认证业务逻辑层
// //!
// //! 处理密码哈希、JWT Token 生成/验证等核心认证逻辑。
//
// use jsonwebtoken::{encode, decode, Header, Algorithm, Validation, EncodingKey, DecodingKey};
// use bcrypt::{hash, verify, DEFAULT_COST};
// use chrono::{Utc, Duration};
// use crate::login::model::AuthResponse;
// use crate::myconfig::get_config;
//
// /// JWT Access Token Claims
// #[derive(Debug, serde::Serialize, serde::Deserialize)]
// pub struct Claims {
//     /// Subject (用户 ID 字符串)
//     pub sub: String,
//     /// 用户 ID
//     pub user_id: i64,
//     /// 用户名
//     pub username: String,
//     /// 过期时间戳
//     pub exp: usize,
//     /// 签发时间戳
//     pub iat: usize,
//     /// Token 类型: "access"
//     pub token_type: String,
// }
//
// /// JWT Refresh Token Claims
// #[derive(Debug, serde::Serialize, serde::Deserialize)]
// pub struct RefreshClaims {
//     /// Subject (用户 ID 字符串)
//     pub sub: String,
//     /// 用户 ID
//     pub user_id: i64,
//     /// 过期时间戳
//     pub exp: usize,
//     /// 签发时间戳
//     pub iat: usize,
//     /// Token 类型: "refresh"
//     pub token_type: String,
// }
//
// /// 认证服务 - 无状态业务逻辑
// pub struct AuthService;
//
// impl AuthService {
//     /// 使用 bcrypt 对密码进行哈希
//     pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
//         hash(password, DEFAULT_COST)
//     }
//
//     /// 验证密码是否匹配哈希值
//     pub fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
//         verify(password, hash)
//     }
//
//     /// 获取 JWT 签名密钥
//     fn get_jwt_secret() -> Vec<u8> {
//         get_config().jwt.secret.as_bytes().to_vec()
//     }
//
//     /// 生成 Access Token (短期，如 30 分钟)
//     pub fn generate_access_token(user_id: i64, username: &str) -> Result<String, jsonwebtoken::errors::Error> {
//         let config = get_config();
//         let now = Utc::now();
//         let exp = now + Duration::minutes(config.jwt.access_token_expire_minutes);
//
//         let claims = Claims {
//             sub: user_id.to_string(),
//             user_id,
//             username: username.to_string(),
//             exp: exp.timestamp() as usize,
//             iat: now.timestamp() as usize,
//             token_type: "access".to_string(),
//         };
//
//         encode(&Header::default(), &claims, &EncodingKey::from_secret(&Self::get_jwt_secret()))
//     }
//
//     /// 生成 Refresh Token (长期，如 30 天)
//     pub fn generate_refresh_token(user_id: i64) -> Result<String, jsonwebtoken::errors::Error> {
//         let config = get_config();
//         let now = Utc::now();
//         let exp = now + Duration::minutes(config.jwt.refresh_token_expire_minutes);
//
//         let claims = RefreshClaims {
//             sub: user_id.to_string(),
//             user_id,
//             exp: exp.timestamp() as usize,
//             iat: now.timestamp() as usize,
//             token_type: "refresh".to_string(),
//         };
//
//         encode(&Header::default(), &claims, &EncodingKey::from_secret(&Self::get_jwt_secret()))
//     }
//
//     /// 验证 Access Token 并返回 Claims
//     pub fn validate_access_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
//         let mut validation = Validation::new(Algorithm::HS256);
//         validation.validate_exp = true;
//         decode::<Claims>(token, &DecodingKey::from_secret(&Self::get_jwt_secret()), &validation)
//             .map(|data| data.claims)
//     }
//
//     /// 验证 Refresh Token 并返回 Claims
//     pub fn validate_refresh_token(token: &str) -> Result<RefreshClaims, jsonwebtoken::errors::Error> {
//         let mut validation = Validation::new(Algorithm::HS256);
//         validation.validate_exp = true;
//         decode::<RefreshClaims>(token, &DecodingKey::from_secret(&Self::get_jwt_secret()), &validation)
//             .map(|data| data.claims)
//     }
//
//     /// 创建完整的认证响应 (access_token + refresh_token)
//     pub fn create_auth_response(user_id: i64, username: &str) -> Result<AuthResponse, jsonwebtoken::errors::Error> {
//         let access_token = Self::generate_access_token(user_id, username)?;
//         let refresh_token = Self::generate_refresh_token(user_id)?;
//         let config = get_config();
//
//         Ok(AuthResponse {
//             access_token,
//             refresh_token,
//             token_type: "Bearer".to_string(),
//             expires_in: config.jwt.access_token_expire_minutes * 60,
//         })
//     }
// }

use std::collections::HashMap;
use crate::login::model::{LoginRequest, UserResponse,RefreshRequest};
use crate::utils::jwt;


pub async fn login_service(data:LoginRequest) ->(RefreshRequest,UserResponse)
{
    //TODO: 这里可以添加实际的登录逻辑，例如验证用户名和密码，生成 JWT 等
    tracing::info!("登录请求");
    let tmpjwt=jwt::encode_token("1234567",20).unwrap();
    let jwtru=RefreshRequest{
        token:tmpjwt
    };
    (jwtru,UserResponse{email:"12344".to_string(),username:"sdfsdf".to_string(),id:123})
}














pub async  fn chuli() ->HashMap<String,String>
{
    let mut a=HashMap::new();
    a.insert(String::from("信息"),String::from("这是后端返回的信息"));
    return a;

}
pub async fn kaishi()->Vec<UserResponse>
{
    let mut a:Vec<UserResponse>=Vec::new();
    let mut data=UserResponse {
        username: "123456".to_string(),
        email: "没有邮箱.".to_string(),
        id: 10
    };
    a.push(data);
    a
}