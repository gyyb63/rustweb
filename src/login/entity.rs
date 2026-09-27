use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
//用户表
struct SysUser
{
    id:i64,
    username:String,
    password_hash:String,
    email:String,
    phone:String,
    status:String,
    name:String,
    create_time:DateTime,
    update_time:DateTime,
}

