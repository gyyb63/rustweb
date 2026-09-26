use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
//用户表
struct sysUser
{
    id:i64,
    username:String,
    password_hash:String,
    email:String,
    phone:String,
    status:String,
    name:String,
    createTime:DateTime,
    updateTime:DateTime,
}

