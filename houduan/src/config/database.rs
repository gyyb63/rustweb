use serde::{Deserialize, Serialize};



#[derive(Debug,Deserialize,Clone)]
pub struct DatabaseConfig
{
    mysql:Option<MysqlConfig>,
    /// Redis 配置（预留字段，当前未接入；config.yml.bak 尚无 redis 节）
    #[allow(dead_code)]
    redis:Option<RedisConfig>
}

impl DatabaseConfig
{
    pub fn get_mysql(&self)->Result<&MysqlConfig,String>
    {
        self.mysql.as_ref().ok_or_else(|| "数据库链接失败".to_string())
    }
}


#[derive(Debug, Clone, Deserialize)]
pub struct MysqlConfig {
    /// 数据库主机地址
    pub host: String,
    /// 端口（可选，默认 3306）
    #[serde(default = "default_port")]
    pub port: u16,
    /// 数据库用户名
    pub username: String,
    /// 数据库密码
    pub password: String,
    /// 数据库名称
    pub dbname: String,
    /// 连接池最大连接数
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    /// 连接池最小连接数
    #[serde(default = "default_min_connections")]
    pub min_connections: u32,
    /// 连接超时（秒）
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_secs: u64,
    /// 空闲超时（秒）
    #[serde(default = "default_idle_timeout")]
    pub idle_timeout_secs: u64,
}
impl MysqlConfig {
    pub fn url(&self)->String
    {
        format!("mysql://{}:{}@{}:{}/{}?charset=utf8mb4",self.username,self.password,self.host,self.port,self.dbname)
    }
}
fn default_port() -> u16 { 3306 }
fn default_max_connections() -> u32 { 10 }
fn default_min_connections() -> u32 { 2 }
fn default_connect_timeout() -> u64 { 8 }
fn default_idle_timeout() -> u64 { 600 }

#[derive(Debug,Serialize,Deserialize,Clone)]
struct RedisConfig
{

}

// database:
//   url: "mysql://root:371727@127.0.0.1:3306/herb?charset=utf8mb4&timezone=UTC"
//   max_connections: 20
//   min_connections: 5
//   connect_timeout_sec: 10
//   idle_timeout_sec: 600
//   max_lifetime_sec: 1800
//   log_level: "debug"  # sqlx::query 日志级别