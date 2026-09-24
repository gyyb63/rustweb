use serde::Deserialize;

//服务基础配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    host: String,
    port: u16,
    #[serde(default)]
    workers: usize,
}

impl  ServerConfig {
    pub fn get_host(&self)->String
    {
        self.host.clone()
    }
    pub fn get_port(&self)->u16
    {
        self.port
    }
}