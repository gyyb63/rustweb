use serde::Deserialize;

/// 服务基础配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    /// 监听地址（对应 config.yml.bak `server.host`）
    host: String,
    /// 监听端口（对应 config.yml.bak `server.port`）
    port: u16,
    /// 工作线程数（预留字段，当前由 tokio 运行时自行管理）
    #[serde(default)]
    #[allow(dead_code)]
    workers: usize,
}

impl ServerConfig {
    /// 获取监听地址
    pub fn get_host(&self) -> String {
        self.host.clone()
    }

    /// 获取监听端口
    pub fn get_port(&self) -> u16 {
        self.port
    }
}