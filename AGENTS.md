# AGENTS.md - rustxm (中药材管理系统)

## 项目概览
- **框架**: Axum 0.8.9 + Sea-ORM 1.x + SQLx (MySQL) + Tokio
- **配置**: `config` crate (YAML) + `once_cell::sync::Lazy` 单例
- **认证**: JWT (jsonwebtoken) + bcrypt 密码哈希
- **入口**: `src/main.rs` → `rustxm::run()` (在 `src/lib.rs`)

## 关键命令
```bash
# 构建/检查
cargo check

# 运行 (需 MySQL 运行在 3306)
cargo run

# 测试
cargo test
```

## 配置加载 (src/myconfig/mod.rs)
- 基础文件: `config.yml` (工作目录)
- 环境覆盖: `config.{APP_ENV}.yml` (如 `config.production.yml`)
- 环境变量: `APP_<SECTION>__<KEY>` (如 `APP_DATABASE__URL`)
- 优先级: base < env-file < env-vars
- 访问: `myconfig::get_config()` 返回 `&'static AppConfig`
- **注意**: `AppConfig` 中仅启用了 `server` 字段，其余 (database, jwt, security, cors, logging) 均被注释

## 运行前提
**MySQL 必须先启动并可连接**，否则 `cargo run` 会因数据库连接超时而 panic：
```
Failed to connect to database: Conn(SqlxError(PoolTimedOut))
```
检查: `mysql -h 127.0.0.1 -u root -p371727`

## 当前代码状态
**lib.rs 中数据库连接和认证路由均被注释**：
- `Database::connect()` 调用被注释 (line 11-13)
- `login::routes(state)` 挂载被注释 (line 19)
- 当前仅运行 Hello World 端点

## 模块结构
```
src/
├── main.rs              # 程序入口
├── lib.rs               # 库入口，挂载路由，初始化 DB (当前注释)
├── myconfig/
│   └── mod.rs           # 配置加载 + 单例
│   └── serverConfig.rs  # ServerConfig 结构体 (私有字段)
└── login/               # 认证模块
    ├── mod.rs           # 路由聚合 (/auth/*)
    ├── model.rs         # 请求/响应结构体
    ├── service.rs       # 业务逻辑 (JWT, bcrypt)
    ├── handler.rs       # HTTP 处理器
    ├── entity.rs        # Sea-ORM 实体 (users 表)
    ├── repository.rs    # 数据访问层
    └── auth_middleware.rs # JWT 中间件 + Token 黑名单
```

## 认证路由 (挂载在 `/auth`，当前未启用)
| 方法 | 路径 | 说明 |
|------|------|------|
| POST | /login | 登录，返回 access+refresh token |
| POST | /register | 注册 |
| POST | /refresh | 刷新 access token |
| POST | /logout | 登出 (Redis 黑名单 TODO，当前内存实现) |
| GET  | /me | 当前用户 (需中间件保护) |

## HTTP 测试文件
- `http/auth_test.http` - 支持自动提取 token (需 VS Code REST Client)，**端口写死 8000**
- `http/login.http` - 简单版
- **实际端口: 8080** (见 `config.yml:server.port`)

## 常见坑
1. **端口不匹配** - 配置是 8080，测试文件用 8000，别请求错端口
2. **数据库未启动** - 服务启动即连 DB (启用后)，失败直接 panic
3. **Axum 版本锁定** - `axum = "=0.8.9"` (避免 0.7/0.8 breaking changes)
4. **字段私有** - `ServerConfig` 用 `get_host()`/`get_port()` 访问
5. **认证未启用** - 须取消注释 lib.rs 中 DB 连接和路由挂载

## 环境变量示例
```bash
# 覆盖数据库连接
APP_DATABASE__URL="mysql://user:pass@host:3306/db" cargo run

# 切换环境配置文件
APP_ENV=production CONFIG_DIR=/etc/myapp cargo run
```

## 待实现/已知 TODO
- Redis 替代内存 Token 黑名单 (logout, auth_middleware)
- 完整配置结构体启用 (database, jwt, security, cors, logging)
- 测试用例 (目前无 tests/ 目录)
- 权限系统、中药材业务模块