use std::hint::select_unpredictable;

use serde::{Deserialize, Serialize};


//   secret: "herb-mgmt-super-secret-key-change-in-production-min-32-chars"
//   algorithm: "HS256"
//   access_token_expire_minutes: 30
//   refresh_token_expire_minutes: 1800  # 30天
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct jwtConfig
{
    secret:String,
    algorithm:String,
    access_token_expire_minutes:i64,
    refresh_token_expire_minutes:i64
} 
impl jwtConfig {
    pub fn get_expire_minutes(&self)->i64
    {
        self.access_token_expire_minutes
    }
    pub fn get_secret(&self)->&String
    {
        &self.secret
    }
}