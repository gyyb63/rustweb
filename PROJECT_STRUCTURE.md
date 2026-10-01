# rustxm 项目结构文档

| 项目 | 内容 |
|------|------|
| **文档版本** | v0.3.0 |
| **最后更新** | 2026-09-29 |
| **适用范围** | 描述项目目录结构、模块职责与架构现状，供开发协作与毕业设计文档参考 |
| **关联文档** | [AGENTS.md](AGENTS.md)（AI 协作指引）、[apifox-openapi.json](apifox-openapi.json)（接口规范）、[config.yml](config.yml)（配置） |

> **重要约定**：本文档与代码实际状态保持一致是最高优先级。代码中被注释（⏸️）、规划中（📋）的内容均按真实状态标注，不混入"已实现"描述。

---

## 目录

1. [项目概述](#1-项目概述)
2. [阅读约定](#2-阅读约定)
3. [总体架构](#3-总体架构)
4. [目录结构总览](#4-目录结构总览)
5. [模块详解](#5-模块详解)
6. [HTTP 路由与接口](#6-http-路由与接口)
7. [配置说明](#7-配置说明)
8. [当前实现状态](#8-当前实现状态)
9. [已知问题与待规范项](#9-已知问题与待规范项)
10. [开发规范](#10-开发规范)
11. [路线图](#11-路线图)
12. [常见问题排查](#12-常见问题排查)
13. [附录](#13-附录)

---

## 1. 项目概述

| 项目信息 | 说明 |
|----------|------|
| **项目名称** | rustxm（中药材管理系统） |
| **项目类型** | 毕业设计 · 后端 RESTful API 服务 |
| **当前版本** | `0.1.0`（见 `Cargo.toml`） |
| **语言 / 版本** | Rust（edition 2021） |
| **Web 框架** | Axum 0.8.9 + axum-extra 0.12 |
| **ORM / 数据库** | Sea-ORM 2.0.4（MySQL，运行时 tokio-rustls） |
| **配置管理** | config 0.14（YAML）+ once_cell 1.19（单例） |
| **日志追踪** | tracing 0.1.44 + tracing-subscriber 0.3.23 |
| **认证相关** | jsonwebtoken 11.1.0（HS256）+ bcrypt 0.16（RBAC 权限写入 JWT Claims） |
| **异步运行时** | Tokio 1.x |

### 1.1 依赖清单（依据 `Cargo.toml`）

| 分组 | 依赖 | 版本 | 说明 |
|------|------|------|------|
| Web | `axum` | 0.8.9 | 启用 `multipart` feature |
| Web | `axum-extra` | 0.12 | `typed-header` |
| 数据库 | `sea-orm` | 2.0.4 | `sqlx-mysql`、`runtime-tokio-rustls`、`macros`、`with-json` |
| 数据库 | `sqlx` | 0.9.0 | MySQL 驱动（经 sea-orm 传递） |
| 序列化 | `serde` / `serde_json` | 1.x | — |
| 配置 | `config` | 0.14 | 启用 `yaml` |
| 配置 | `once_cell` | 1.19 | `Lazy` 单例 |
| 认证 | `jsonwebtoken` | 11.1.0 | 启用 `aws_lc_rs`；JWT 签发/验证 |
| 认证 | `bcrypt` | 0.16 | 密码哈希校验 |
| 异步 | `tokio` | 1.x | `full` + `macros` |
| 异步 | `async-trait` | 0.1 | 异步 trait |
| 日志 | `tracing` / `tracing-subscriber` | 0.1.44 / 0.3.23 | `env-filter`、`fmt`、`json` |
| 工具 | `chrono` / `uuid` / `csv` | 0.4 / 1.x / 1.3 | 时间、唯一 ID、CSV |

> 说明：无 `tower-http`、无 `redis`、无 `thiserror`，中间件全部基于 `axum::middleware::from_fn(_with_state)` 实现，令牌黑名单为内存实现。

---

## 2. 阅读约定

本文档统一使用以下状态标记：

| 标记 | 含义 |
|------|------|
| ✅ | 已启用，可实际运行 |
| ⏳ | 已生效但为占位/演示实现，尚未接入真实逻辑 |
| ⏸️ | 代码已写出但被整体注释，当前不生效 |
| 📋 | 规划中，尚未实现 |
| ⚠️ | 存在命名不一致、占位实现或其他需要关注的问题 |

目录树中无标记的文件默认为 ✅ 状态。

---

## 3. 总体架构

### 3.1 分层架构图（当前真实形态）

```
┌────────────────────────────────────────────────────────────┐
│ 接入层                                                        │
│   main.rs ──► rustxm::run() (lib.rs)                         │
│   ① 加载配置(get_config) ② 初始化日志(logging.init)           │
│   ③ 连接 MySQL ④ 构建 AppState{db, token_blacklist}           │
│   ⑤ 构建 Router ⑥ 绑定 127.0.0.1:8080 ⑦ axum::serve           │
└───────────────────────────┬────────────────────────────────┘
                            │
┌───────────────────────────▼────────────────────────────────┐
│ 拦截器层 (src/interceptors/) —— 全局: request_logger(响应日志) │
│   /auth 路由组: auth_middleware(认证) → permission_middleware │
│   (权限, 仅 admin-only 等路由) → handler                      │
└───────────────────────────┬────────────────────────────────┘
                            │
┌───────────────────────────▼────────────────────────────────┐
│ 路由层（6 条生效）                                              │
│   GET  /                 ──► imagea1（演示端点）               │
│   POST /auth/login|refresh （公开）                             │
│   POST /auth/logout、GET /auth/me（认证拦截器）                │
│   GET  /auth/admin-only（认证 + 权限拦截器，演示）              │
└───────────────────────────┬────────────────────────────────┘
                            │
┌───────────────────────────▼────────────────────────────────┐
│ 业务层 (src/login/)                                            │
│   ✅ entity.rs     3 个 Sea-ORM 实体（sys_user/sys_role/      │
│                    sys_user_role）                            │
│   ✅ repository.rs UserRepository（3 个查询）                  │
│   ✅ model.rs      DTO（登录/刷新/登出契约）                   │
│   ✅ service.rs    登录/刷新/登出业务（bcrypt + JWT 签发）      │
│   ✅ handler.rs    提取 → Service → Rapi 包装                  │
└───────────────────────────┬────────────────────────────────┘
                            │
┌───────────────────────────▼────────────────────────────────┐
│ 基础设施层                                                     │
│   ✅ myconfig/  配置加载 + 单例（server/database/jwt/logging） │
│   ✅ utils/     Rapi 统一响应、TokenBlacklist 黑名单、AppState │
│                 jwt.rs（Claims/TokenType 签发与解析）          │
└───────────────────────────┬────────────────────────────────┘
                            │
┌───────────────────────────▼────────────────────────────────┐
│ 数据层（已接入）                                                │
│   ✅ lib.rs 中 Database::connect + AppState{db}              │
│   ✅ repository.rs 通过 Sea-ORM 查询 MySQL（herb 库）          │
│   表: sys_user / sys_role / sys_user_role（建表脚本 sql/）    │
└────────────────────────────────────────────────────────────┘
```

### 3.2 依赖原则

- 自上而下依赖：`路由层 → 业务层 → 基础设施层`，反向不成立。
- `interceptors/` 为横切关注点层，被 `login`（路由装配）与 `lib.rs`（全局日志层）依赖；拦截器只依赖 `utils`（Rapi/TokenBlacklist/jwt），不依赖业务模块。
- `myconfig`、`utils` 属于基础设施，由上层模块依赖，自身不依赖业务模块。
- `utils` 模块为私有（`mod utils;`），仅 crate 内部可见。
- Handler/拦截器通过 `AppState` 共享 `DatabaseConnection` 与 `TokenBlacklist`；认证拦截器将 `AuthUser` 注入请求扩展，下游经 `Extension<AuthUser>` 提取。

---

## 4. 目录结构总览

### 4.1 根目录

```
rustxm/
├── .git/                      # Git 版本库（本地仓库）
├── .gitignore                 # 版本控制忽略规则
├── .vscode/
│   └── launch.json            # VS Code 调试配置（cargo run 启动）
├── src/                       # 源代码（详见 §4.2）
├── sql/                       # 建表与种子数据脚本（user.sql / herb.sql）
├── target/                    # 编译产物（debug/release，不入版控）
├── AGENTS.md                  # AI 协作开发指引
├── apifox-openapi.json        # OpenAPI 3.0.3 接口文档（可导入 Apifox）
├── Cargo.toml                 # 包元数据与依赖声明
├── Cargo.lock                 # 依赖版本锁定（需提交版控，保证可复现构建）
├── config.yml                 # 主配置文件（当前唯一配置文件）
├── PROJECT_STRUCTURE.md       # 本文档
└── README.md                  # ⚠️ 仅占位内容（"# rustxm1"），待完善
```

**根目录文件说明**

| 文件 | 职责 | 状态 |
|------|------|------|
| `Cargo.toml` | 包元数据（名称、版本、edition、license）、运行时/开发/构建依赖 | ✅ |
| `Cargo.lock` | 锁定全部传递依赖的具体版本 | ✅ |
| `config.yml` | 全部配置段（server/database/jwt/security/cors/logging），详见 [§7](#7-配置说明) | ✅ |
| `sql/user.sql` | `sys_user`/`sys_role`/`sys_user_role` 建表 + 种子数据（密码均为 `123456` 的 bcrypt 哈希） | ✅ |
| `sql/herb.sql` | 药材相关表（herb_origin/herb_category/herb_material/herb_origin_material）建表脚本 | ✅ |
| `apifox-openapi.json` | OpenAPI 3.0.3 规范文档，描述 `/auth/*` 接口 | ✅ |
| `AGENTS.md` | AI 协作开发指引（⚠️ 部分内容已滞后于代码，待同步） | ⚠️ |
| `README.md` | ⚠️ 占位内容，未包含项目介绍 | ⚠️ |
| `.vscode/launch.json` | IDE 调试启动配置 | ✅ |
| `.gitignore` | 忽略 `target/` 等产物 | ✅ |

### 4.2 源代码树（`src/`）

```
src/
├── main.rs                     # 程序入口：#[tokio::main] → rustxm::run()
├── lib.rs                      # 库入口：配置/日志/DB/AppState/路由装配，挂载全局日志拦截器
│
├── interceptors/               # ─── 横切关注点：拦截器集中管理 ───
│   ├── mod.rs                  # 模块聚合 + 再导出（AuthUser/ApiError/PermissionPolicy/request_logger）
│   ├── error.rs                # ApiError 统一错误（400/401/403/404/500 + IntoResponse）
│   ├── auth.rs                 # 认证拦截器（Bearer 提取/黑名单/解码/过期处理/AuthUser 注入）
│   ├── permission.rs           # 权限拦截器（RBAC，PermissionPolicy，校验 JWT Claims）
│   └── response.rs             # 响应拦截器（请求日志：方法/路径/状态码/耗时）
│
├── myconfig/                   # ─── 基础设施：配置管理 ───
│   ├── mod.rs                  # AppConfig 定义、分层加载、CONFIG 单例、get_config()
│   ├── server_config.rs        # ServerConfig {host, port, workers}
│   ├── dbconfig.rs             # DatabaseConfig/MysqlConfig（Redis 预留未接入）
│   ├── jwtconfig.rs            # JwtConfig（secret/algorithm/access/refresh 过期时间）
│   └── logconfig.rs            # LoggingConfig {log_level, log_format} + init()
│
├── login/                      # ─── 业务：认证模块（路由前缀 /auth）───
│   ├── mod.rs                  # routes()：public/protected/admin_only 三组路由 + 拦截器挂载
│   ├── model.rs                # DTO：LoginRequest/AuthResponse/LoginResponse/UserResponse 等
│   ├── entity.rs               # 3 个 Sea-ORM 实体子模块（sys_user/sys_role/sys_user_role）
│   ├── repository.rs           # UserRepository（find_by_username/find_by_id/find_roles_by_user_id）
│   ├── service.rs              # 登录/刷新/登出业务（bcrypt 校验 + JWT 签发）；kaishi/chuli 演示函数
│   └── handler.rs              # login/refresh/logout/me/admin_only 五个 handler
│
├── herb/                       # 📋 业务：药材模块（占位，未在 lib.rs 声明）
│   ├── mod.rs                  # 空文件（0 字节）
│   └── herb_category/          # 药材分类子模块
│       └── mod.rs              # 空文件（0 字节）
│
└── utils/                      # ─── 基础设施：通用工具（私有模块）───
    ├── mod.rs                  # Rapi<T> 统一响应、TokenBlacklist 黑名单、AppState
    └── jwt.rs                  # Claims/TokenType/TokenInput + encode_token/decode_token
```

---

## 5. 模块详解

### 5.1 程序入口（`main.rs` / `lib.rs`）

启动流程（当前生效路径）：

```text
main.rs
  └─ #[tokio::main] async fn main()
       └─ rustxm::run()                          // lib.rs
            ├─ myconfig::get_config()            // 首次调用触发 Lazy 加载配置
            ├─ config.logging.init()             // 初始化 tracing 日志
            ├─ Database::connect(mysql url)      // 连接 MySQL（herb 库，失败则 panic）
            ├─ AppState { db, token_blacklist }  // 全局状态（TokenBlacklist 内存黑名单）
            ├─ Router::new()
            │    .route("/", get(imagea1))       // 演示端点
            │    .nest("/auth", login::routes(state))
            │    .layer(from_fn(request_logger)) // 全局响应日志拦截器
            └─ TcpListener::bind("{host}:{port}") + axum::serve
```

- `lib.rs` 模块声明：`pub mod interceptors;`、`pub mod myconfig;`、`pub mod login;`、`mod utils;`（私有）。
- ✅ 服务需要可连接的 MySQL（`655` 号端口自身监听 8080）；`Database::connect` 失败会 panic。
- `axum::serve` 直接使用 `tokio::net::TcpListener`，未引入 `tokio-util` 优雅停机。

### 5.2 配置模块（`src/myconfig/`）

#### 5.2.1 加载流程（`mod.rs` 的 `AppConfig::load()`）

```text
优先级由低到高：
config.yml（必填）  <  config.{APP_ENV}.yml（可选）  <  环境变量 APP_*（__ 分隔）
```

| 变量 | 默认值 | 作用 |
|------|--------|------|
| `APP_ENV` | `development` | 选择环境覆盖文件 `config.{APP_ENV}.yml` |
| `CONFIG_DIR` | `.` | 配置文件所在目录 |

#### 5.2.2 `AppConfig` 字段启用状态

```rust
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,           // ✅ 启用
    pub database: DatabaseConfig,       // ✅ 启用（mysql；redis 预留字段未配置）
    pub jwt: JwtConfig,                 // ✅ 启用（登录签发/拦截器验签均读取）
    // pub security: SecurityConfig,     // ⏸️ 注释（登录失败锁定等规划项）
    // pub cors: CorsConfig,             // ⏸️ 注释（CORS 规划项）
    pub logging: LoggingConfig,         // ✅ 启用
}
```

#### 5.2.3 全局访问

- 单例：`pub static CONFIG: Lazy<AppConfig>`，首次访问时加载，失败直接 panic。
- 取用：`myconfig::get_config() -> &'static AppConfig`。

#### 5.2.4 子结构体

| 文件 | 结构体 | 字段 | 说明 |
|------|--------|------|------|
| `server_config.rs` | `ServerConfig` | `host`、`port`、`workers`（预留） | 私有字段，经 `get_host()` / `get_port()` 访问 |
| `dbconfig.rs` | `DatabaseConfig` | `mysql`、`redis`（预留未接入） | `get_mysql()` 返回 `Result`；`MysqlConfig::url()` 拼接连接串 |
| `dbconfig.rs` | `MysqlConfig` | `host/port/username/password/dbname/max_connections/...` | 连接池参数已定义（⚠️ 暂未通过 `ConnectOptions` 实际应用） |
| `jwtconfig.rs` | `JwtConfig` | `secret`、`algorithm`、`access_token_expire_minutes`、`refresh_token_expire_minutes` | `get_secret()` / `get_expire_minutes()`（access）/ `get_refresh_expire_minutes()` |
| `logconfig.rs` | `LoggingConfig` | `log_level`、`log_format` | `init()`：按 `log_format == "json"` 选择 JSON / 纯文本输出 |

### 5.3 认证模块（`src/login/`）

模块内文件实际状态一览：

| 文件 | 状态 | 当前内容 |
|------|------|----------|
| `mod.rs` | ✅ | `routes()` 挂载三组路由：公开（login/refresh）、受保护（logout/me，认证拦截器）、admin-only（认证+权限拦截器） |
| `model.rs` | ✅ | 6 个 DTO：`LoginRequest`、`RegisterRequest`（预留）、`RefreshRequest`、`AuthResponse`、`LoginResponse`、`UserResponse`（含 `roles`） |
| `entity.rs` | ✅ | 3 个 Sea-ORM 实体子模块：`sys_user`（`password_hash` 映射库列 `password`；password/email/phone/status/name 声明为 `Option` 兼容 NULL）、`sys_role`（`roleCode`/`roleName` 驼峰列标注）、`sys_user_role`（`userId`/`roleId` 标注） |
| `repository.rs` | ✅ | `UserRepository::find_by_username` / `find_by_id` / `find_roles_by_user_id`（两段查询联表角色与权限编码） |
| `service.rs` | ✅ | `login_service`（bcrypt spawn_blocking 校验 + 状态检查 + 角色联查 + 双令牌签发）、`refresh_service`、`logout_service`；保留 `kaishi`/`chuli`（演示） |
| `handler.rs` | ✅ | 5 个 handler（login/refresh/logout/me/admin_only），统一返回 `Result<Rapi<T>, ApiError>` |

登录业务流（`login_service`）：查用户 → 状态校验（1=正常）→ bcrypt 校验（阻塞线程池）→ 联表角色权限 → 签发 access（30min，含 roles/permissions claims）+ refresh（30 天，claims 最小化）。

> ⚠️ 命名问题：`chenggon`、`kaishi`、`chuli` 等拼音标识符不符合规范，见 [§9](#9-已知问题与待规范项)。

### 5.4 通用工具（`src/utils/`）

#### 5.4.1 `Rapi<T>` —— 统一响应包装（所有接口的实际响应格式）

```rust
#[derive(Deserialize, Serialize)]
pub struct Rapi<T> {
    code: Option<i32>,   // 200 成功；400/401/403/404/500 错误（与 HTTP 状态码一致）
    msg: Option<String>, // 提示信息
    data: Option<T>,     // 业务数据（错误时为 null）
}
```

- 构造函数：`Rapi::chenggon(data)`（成功）、`Rapi::err_with_code(code, msg)`、`Rapi::err(msg)`（= 500）。
- 实现 `IntoResponse`，由 Axum 自动序列化为 JSON。
- handler 统一返回 `Result<Rapi<T>, ApiError>`；拦截器错误直接 `ApiError::into_response()`，响应体同为 `{code, msg, data:null}`。

#### 5.4.2 `TokenBlacklist` —— 内存令牌黑名单

- 结构：`Arc<tokio::sync::RwLock<HashSet<String>>>`，`Clone + Default`，多任务共享。
- 接口：`add(token)` / `contains(token)` / `remove(token)`（remove 供未来清理任务使用）。
- 用途：登出令牌加入黑名单，认证拦截器与 refresh 接口命中即拒绝；⚠️ 内存存储，重启清空，后续规划迁移 Redis。

#### 5.4.3 `AppState` —— 全局应用状态

```rust
#[derive(Clone)]
pub struct AppState {
    pub db: sea_orm::DatabaseConnection,  // 数据库连接（repository 层使用）
    pub token_blacklist: TokenBlacklist,  // 黑名单（登出 handler 与认证拦截器共享）
}
```

#### 5.4.4 `jwt.rs` —— JWT 工具

| 符号 | 说明 |
|------|------|
| `Claims` | `sub:i32 / username / roles:Vec<String> / permissions:Vec<String> / exp:u64 / iat:u64 / typ:String` |
| `TokenType` | `Access` / `Refresh`（过期时间与 typ 声明按类型区分） |
| `TokenInput` | 签发入参（user_id/username/roles/permissions） |
| `encode_token(&TokenInput, TokenType)` | 签发；算法硬编码 HS256（`jwt.algorithm` 配置预留扩展） |
| `decode_token(&str, &[u8])` | 解析验证；`validate_aud=false`、`leeway=0`（过期即时生效）；`ExpiredSignature` 可与无效令牌区分 |

### 5.5 拦截器模块（`src/interceptors/`）

所有拦截器（axum 中间件）代码集中管理，文件职责：

| 文件 | 职责 | 关键符号 |
|------|------|----------|
| `error.rs` | 统一错误（错误统一捕获核心） | `ApiError`（BadRequest 400 / Unauthorized 401 / Forbidden 403 / NotFound 404 / Internal 500）、`code()`、`msg()`、`to_raphi()`、`IntoResponse`、`From<DbErr>` |
| `auth.rs` | 认证拦截器（请求侧） | `AuthUser`、`extract_bearer_token()`、`auth_middleware()` |
| `permission.rs` | 权限拦截器（请求侧，RBAC） | `PermissionPolicy(&'static str)`、`permission_middleware()` |
| `response.rs` | 响应拦截器（请求日志） | `request_logger()`（方法/路径/状态码/耗时，tracing::info 输出） |
| `mod.rs` | 聚合与再导出 | `pub use` AuthUser / ApiError / PermissionPolicy / request_logger |

- **认证拦截器流程**：提取 Bearer → 黑名单（先于解码）→ 解码（过期→"令牌已过期"、其他→"令牌无效"）→ typ=="access" 校验 → 注入 `Extension<AuthUser>`。
- **权限拦截器流程**：从 `Extension<AuthUser>` 读取，放行条件 = permissions 含 `"*"`（超管）|| roles 含策略 || permissions 含策略；否则 403。权限数据登录时写入 JWT，请求期不查库。
- **挂载方式**：`middleware::from_fn_with_state` 传入 `TokenBlacklist`（认证）或 `PermissionPolicy`（权限）；洋葱序——先挂内层（permission）再挂外层（auth），实际执行 `auth → permission → handler`。

### 5.6 药材业务模块（`src/herb/`）📋

占位目录，尚未接入编译。**后续所有药材相关业务模块一律在 `herb/` 下以子目录形式组织**：

```text
herb/
├── mod.rs              # 药材模块入口（当前为空文件）
├── herb_category/      # 药材分类子模块
│   └── mod.rs          # 当前为空文件
└── (后续子模块...)      # 药材档案、入库、出库、库存、溯源、质检等
```

| 文件 | 状态 | 说明 |
|------|------|------|
| `mod.rs` | 📋 空文件（0 字节） | 药材模块入口占位 |
| `herb_category/mod.rs` | 📋 空文件（0 字节） | 药材分类子模块占位 |

**组织约定**：

- `herb/` 是药材业务的顶层命名空间目录，各业务领域（药材分类 `herb_category`、药材档案、库存等）均作为其子目录。
- 每个子模块内部按 [§10.2](#102-模块内分层) 的分层惯例组织（`entity.rs` / `repository.rs` / `model.rs` / `service.rs` / `handler.rs` / `mod.rs`）。
- ⚠️ 当前尚未在 `lib.rs` 中声明（无 `mod herb;`），空文件不参与编译；开始开发时需在 `lib.rs` 挂载模块并注册对应路由。

---

## 6. HTTP 路由与接口

### 6.1 现行路由（✅ 可实际访问）

| 方法 | 路径 | 处理函数 | 拦截器 | 行为 |
|------|------|----------|--------|------|
| GET | `/` | `imagea1`（`lib.rs`） | 全局日志 | ⏳ 演示端点，调用 `kaishi()` 返回硬编码 `Vec<UserResponse>` |
| POST | `/auth/login` | `handler::login` | 全局日志 | 校验用户名/密码，签发令牌对 + 用户信息（含角色） |
| POST | `/auth/refresh` | `handler::refresh` | 全局日志 | 校验 refresh token（类型/黑名单/用户状态），重签令牌对 |
| POST | `/auth/logout` | `handler::logout` | 认证 | 将请求体中令牌加入黑名单（非法 JWT → 400） |
| GET | `/auth/me` | `handler::me` | 认证 | 返回当前用户信息（Extension 取 AuthUser，查库补邮箱） |
| GET | `/auth/admin-only` | `handler::admin_only` | 认证 + 权限("admin") | RBAC 演示端点，非 admin 角色 → 403 |

### 6.2 统一响应格式

所有端点均通过 `Rapi<T>` 包装，实际 JSON 形如：

```json
{
  "code": 200,
  "msg": "成功",
  "data": {}
}
```

错误场景（handler 返回 `Err(ApiError)` 或拦截器短路）响应体同为 `{code, msg, data:null}`，且 HTTP 状态码与 `code` 一致（400/401/403/404/500）。

**登录成功响应示例**（`data` 为 `LoginResponse`）：

```json
{
  "code": 200,
  "msg": "成功",
  "data": {
    "access_token": "eyJ...",
    "refresh_token": "eyJ...",
    "token_type": "Bearer",
    "expires_in": 1800,
    "user": { "id": 1, "username": "admin", "email": "admin@herb.com", "roles": ["admin"] }
  }
}
```

> ⚠️ 与 `apifox-openapi.json` 中 `{error, message}` 错误契约格式不一致，待统一（见 [§9](#9-已知问题与待规范项)）。

### 6.3 错误码速查

| 场景 | code / HTTP | msg |
|------|-------------|-----|
| 密码错误 | 401 | 用户名或密码错误 |
| 账号禁用 | 403 | 账号已禁用 |
| 用户不存在 | 404 | 用户不存在 |
| 缺少 Authorization 头 | 401 | 缺少认证令牌 |
| 认证头格式错误 | 401 | 认证头格式错误 |
| 令牌已登出 | 401 | 令牌已注销 |
| 令牌过期 | 401 | 令牌已过期（refresh 接口：刷新令牌已过期） |
| 令牌无效 | 401 | 令牌无效（refresh 接口：无效的刷新令牌） |
| 令牌类型错误 | 401 | 令牌类型错误 |
| 权限不足 | 403 | 权限不足 |
| 非法令牌格式（登出） | 400 | 非法的令牌格式 |
| 数据库/内部错误 | 500 | 服务器内部错误 |

---

## 7. 配置说明

### 7.1 `config.yml` 各配置段（当前文件实际内容）

| 配置段 | 关键键 | 现值 / 说明 |
|--------|--------|-------------|
| `server` | `host` / `port` / `workers` | `127.0.0.1` / `8080` / `0`（workers 预留） |
| `database.mysql` | `username` / `password` / `host` / `port` / `dbname` | `root` / `371727` / `127.0.0.1` / `3306` / `herb`（⚠️ 含明文凭据，注意勿提交公开仓库） |
| `database.mysql` | `max_connections` / `min_connections` | `20` / `5`（⚠️ 暂未通过 ConnectOptions 实际应用） |
| `database.mysql` | `connect_timeout_sec` / `idle_timeout_sec` / `max_lifetime_sec` | `10` / `600` / `1800` |
| `jwt` | `secret` / `algorithm` | HS256 密钥（默认值，发布前必须更换）/ `HS256` |
| `jwt` | `access_token_expire_minutes` / `refresh_token_expire_minutes` | `30`（分钟）/ `43200`（分钟，即 30 天） |
| `security` | `login_max_failures` / `login_lockout_seconds` | `5` / `300`（⏸️ 未接入 AppConfig） |
| `security` | `permission_cache_ttl_sec` / `permission_cache_max_size` | `60` / `10000`（⏸️ 未接入） |
| `security` | `bcrypt_cost` | `12`（⏸️ 未接入；bcrypt 校验使用库默认 cost=12，与种子数据一致） |
| `cors` | `allow_origins` / `allow_methods` / `allow_headers` / `max_age_sec` | `["*"]` / 7 种方法 / `["*"]` / `86400`（⏸️ 未接入 AppConfig） |
| `logging` | `log_level` / `log_format` | `info` / `test`（⚠️ 非 `json` 时走纯文本格式） |

### 7.2 环境变量映射（`server`、`database`、`jwt`、`logging` 均生效）

> 命名规范（config 0.14 + `with_prefix("APP").separator("__")`）：前缀与路径级别均用 `__` 连接，
> 即 `APP__<配置段>__<键>`（已实测验证；`APP_<段>__<键>` 单下划线格式不会生效）。

| 配置路径 | 环境变量 | 示例 |
|----------|----------|------|
| `server.host` | `APP__SERVER__HOST` | `0.0.0.0` |
| `server.port` | `APP__SERVER__PORT` | `9000` |
| `database.mysql.username` | `APP__DATABASE__MYSQL__USERNAME` | `root` |
| `database.mysql.password` | `APP__DATABASE__MYSQL__PASSWORD` | `****` |
| `jwt.secret` | `APP__JWT__SECRET` | `...` |
| `jwt.access_token_expire_minutes` | `APP__JWT__ACCESS_TOKEN_EXPIRE_MINUTES` | `30` |
| `logging.log_level` | `APP__LOGGING__LOG_LEVEL` | `debug` |
| `logging.log_format` | `APP__LOGGING__LOG_FORMAT` | `json` |

### 7.3 配置文件发现

- 基础文件名固定为 `config.yml`（不含扩展名前缀的 base 名为 `config`）。
- 环境覆盖文件 `config.{APP_ENV}.yml` 为**可选**，当前仓库中不存在任何覆盖文件。

---

## 8. 当前实现状态

| 能力 | 状态 | 备注 |
|------|------|------|
| 配置加载（分层 + 单例） | ✅ | `server`、`database`、`jwt`、`logging` 字段生效 |
| 日志初始化 | ✅ | `tracing-subscriber`，纯文本或 JSON 格式 |
| HTTP 服务 | ✅ | 端口 8080；启动需要 MySQL 可连接 |
| 数据库连接 | ✅ | `Database::connect`（herb 库）+ `AppState.db` |
| Sea-ORM 实体 | ✅ | `sys_user` / `sys_role` / `sys_user_role` 三实体，驼峰列名已标注 |
| 数据访问层 | ✅ | `UserRepository`（按用户名/主键查询、角色权限联查） |
| 登录接口 | ✅ | bcrypt 校验 + 状态检查 + 双令牌签发（RBAC 权限写入 Claims） |
| 令牌刷新 / 登出 | ✅ | refresh 校验类型/黑名单/用户状态；logout 令牌入内存黑名单 |
| 统一响应 / 统一错误 | ✅ | `Rapi<T>` + `ApiError`（400/401/403/404/500，HTTP 状态码一致） |
| 认证拦截器 | ✅ | Bearer 提取、黑名单、过期区分、AuthUser 注入（`interceptors/auth.rs`） |
| 权限拦截器 | ✅ | RBAC 校验 JWT Claims（`interceptors/permission.rs`），演示端点 `/auth/admin-only` |
| 响应日志拦截器 | ✅ | `interceptors/response.rs`（全局，方法/路径/状态码/耗时） |
| 会话管理（黑名单） | ⏳ | 内存实现（重启清空），Redis 迁移在路线图 v0.3.0 |
| 登录失败锁定 | 📋 | `config.yml` security 节已规划，未实现 |
| CORS / 安全策略配置 | 📋 | `AppConfig` 中 security/cors 字段注释，未接入 |
| 药材业务模块 | 📋 | `src/herb/`、`src/herb/herb_category/` 占位目录已创建（未在 `lib.rs` 声明，不参与编译） |
| 测试（`tests/`） | 📋 | 目录不存在，暂无自动化测试；已通过手工 curl 端到端验证 |

---

## 9. 已知问题与待规范项

| # | 类别 | 位置 | 问题 |
|---|------|------|------|
| 1 | 命名 | `utils/mod.rs`、`login/service.rs`、`lib.rs` | 拼音标识符：`chenggon`、`chuli`、`kaishi`、`imagea1` |
| 2 | 结构 | `lib.rs` | 演示端点逻辑直接写在库入口层，建议迁移至 handler 层 |
| 3 | 规范 | `utils/mod.rs`、`interceptors/error.rs` | `Rapi` 字段私有且无访问器；错误响应格式与 `apifox-openapi.json` 契约（`{error,message}`）不一致，待统一 |
| 4 | 设计 | `interceptors/auth.rs`、`interceptors/error.rs` | 黑名单为内存实现，服务重启后登出令牌全部失效；refresh 令牌未做轮换（rotation），登出仅注销提交的那一枚令牌 |
| 5 | 安全 | `config.yml` | `database.mysql` 含明文密码；jwt secret 为默认值，发布前必须更换 |
| 6 | 安全 | `interceptors/auth.rs` | 未校验 `iss`/`aud` 等标准声明；`jwt.algorithm` 配置预留但算法暂硬编码 HS256 |
| 7 | 配置 | `dbconfig.rs` | `MysqlConfig` 的连接池参数（max/min_connections 等）已定义但未通过 `ConnectOptions` 实际应用 |
| 8 | 文档 | `README.md` | 仅占位内容 `# rustxm1` |
| 9 | 文档 | `AGENTS.md` | 部分描述已滞后于代码（DB 前提、依赖版本、http/ 目录等），待同步 |

---

## 10. 开发规范

### 10.1 命名约定（目标规范）

| 类型 | 约定 | 正例 | 现状反例 |
|------|------|------|----------|
| 文件 / 模块 | `snake_case` | `server_config.rs`、`auth.rs` | — |
| 结构体 / 枚举 | `PascalCase` | `LoginRequest`、`TokenType`、`ApiError` | — |
| 函数 / 变量 | `snake_case`（英文） | `generate_tokens`、`find_by_username` | ⚠️ `chenggon`、`kaishi`、`chuli`（演示遗留） |
| 常量 / 静态 | `SCREAMING_SNAKE_CASE` | `DEFAULT_ACCESS_TTL` | — |
| 注释 | 模块/结构体/枚举/公共方法均需中文注释 | 用途、参数含义、返回值 | — |

### 10.2 模块内分层

```text
login/                # 业务模块示例（组织惯例适用于 herb/ 各子模块）
├── entity.rs          # 领域实体（Sea-ORM 实体宏；多实体拆 pub mod 子模块防宏命名冲突）
├── repository.rs      # 数据访问（依赖 entity + DatabaseConnection）
├── model.rs           # DTO（与 HTTP 契约绑定）
├── service.rs         # 业务用例（依赖 repository；DbErr → ApiError 在 service 层映射）
├── handler.rs         # HTTP 适配（Extractor → Service → Result<Rapi<T>, ApiError>）
└── mod.rs             # 路由聚合（对外唯一入口）

interceptors/          # 横切关注点集中管理（跨模块共用）
├── error.rs           # 统一错误 ApiError（三层共有）
├── auth.rs            # 认证拦截器
├── permission.rs      # 权限拦截器
└── response.rs        # 响应日志拦截器
```

---

## 11. 路线图

| 里程碑 | 状态 | 目标 | 关键任务 |
|--------|------|------|----------|
| **v0.2.0** | ✅ 已完成 | 认证全链路打通 | Sea-ORM 三实体、启用 DB 连接、JWT/bcrypt 真实登录、refresh/logout/me、独立 interceptors 目录（认证/权限/响应日志拦截器）、统一错误 ApiError |
| **v0.3.0** | 📋 | 生产级认证 | Redis 黑名单、refresh 令牌轮换、登录失败锁定（security 节）、速率限制、审计日志 |
| **v0.4.0** | 📋 | 权限系统增强 | RBAC 基础（角色/权限写入 JWT）已具备；补充资源级授权、权限缓存 |
| **v0.5.0** | 📋 | 核心业务 MVP | 药材档案 CRUD、入库/出库、库存预警（`src/herb/` 下组织） |
| **v1.0.0** | 📋 | 交付 | 全模块集成、API 文档同步、测试覆盖（tests/）、部署文档 |

---

## 12. 常见问题排查

| 现象 | 原因 | 解决 |
|------|------|------|
| 服务无法启动，报配置文件错误 | 缺少 `config.yml` 或键缺失 | 确认工作目录/`CONFIG_DIR` 下存在 `config.yml` |
| 启动即 panic「数据库初始化失败」 | MySQL 未运行或连接参数错误/`herb` 库不存在 | 检查 `database.mysql` 配置；建库并执行 `sql/user.sql`（`use herb` 已内嵌） |
| 登录返回 500「服务器内部错误」 | `sys_user` 等表不存在或列不一致 | 执行 `sql/user.sql` 建表与种子数据；实体列名见 `entity.rs` 标注 |
| 登录返回 500，日志含 `Missing value for column 'xxx'` | 该行对应列为 NULL（如手工插入的用户缺 email） | 代码已兼容（password/email/phone/status/name 为 `Option`）；如需修复数据：`SELECT id, username, email, phone, status FROM sys_user WHERE email IS NULL OR phone IS NULL OR status IS NULL;` 后用 `UPDATE` 补齐 |
| 登录返回 401「用户名或密码错误」 | 密码不符 | 种子账号密码均为 `123456`（bcrypt cost=12 哈希） |
| 访问 8080 被拒绝 | 服务绑定的是 `127.0.0.1`，仅本机可访问 | 如需外部访问，改 `server.host` 为 `0.0.0.0` |
| `/auth/me` 返回 401「令牌已注销」 | 该令牌已登出（黑名单）或服务重启后黑名单清空导致需重新登录 | 重新调用 `/auth/login`；黑名单为内存实现，重启即清空 |
| `/auth/admin-only` 返回 403 | 当前角色不满足策略 `admin`（或权限 `*`） | 用 admin 账号登录访问；zhangwei 等 user 角色会被拒绝 |
| 日志输出为纯文本而非 JSON | `logging.log_format` 为 `test`（非 `json`） | 将 `log_format` 改为 `json` |
| 环境变量覆盖不生效 | 变量命名格式不对（应为 `APP__<段>__<键>` 双下划线）或该配置段未在 `AppConfig` 反序列化（security/cors 注释） | 见 [§7.2](#72-环境变量映射serverdatabasejwtlogging-均生效) 与 [§5.2.2](#522-appconfig-字段启用状态) |

---

## 13. 附录

### 13.1 关键符号速查（按文件定位，避免行号漂移）

| 位置 | 符号 | 作用 |
|------|------|------|
| `src/lib.rs` | `run()` / `imagea1()` | 服务装配与启动 / `/` 演示 handler |
| `src/myconfig/mod.rs` | `AppConfig` / `CONFIG` / `get_config()` | 配置结构体 / 单例 / 访问入口 |
| `src/myconfig/jwtconfig.rs` | `JwtConfig`（get_secret/get_expire_minutes/get_refresh_expire_minutes） | JWT 配置访问 |
| `src/myconfig/logconfig.rs` | `LoggingConfig::init()` | 日志初始化 |
| `src/utils/mod.rs` | `Rapi<T>`（chenggon/err/err_with_code）、`TokenBlacklist`、`AppState` | 统一响应 / 黑名单 / 全局状态 |
| `src/utils/jwt.rs` | `Claims` / `TokenType` / `TokenInput` / `encode_token` / `decode_token` | JWT 签发与验证 |
| `src/interceptors/error.rs` | `ApiError`（code/msg/to_raphi/IntoResponse） | 统一错误捕获与出口 |
| `src/interceptors/auth.rs` | `AuthUser` / `extract_bearer_token` / `auth_middleware` | 认证拦截器 |
| `src/interceptors/permission.rs` | `PermissionPolicy` / `permission_middleware` | 权限拦截器 |
| `src/interceptors/response.rs` | `request_logger` | 响应日志拦截器 |
| `src/login/mod.rs` | `routes()` | `/auth` 路由聚合（3 组 + 拦截器挂载） |
| `src/login/handler.rs` | `login` / `refresh` / `logout` / `me` / `admin_only` | 5 个接口 handler |
| `src/login/service.rs` | `login_service` / `refresh_service` / `logout_service` | 认证业务用例 |
| `src/login/repository.rs` | `UserRepository` | 用户与角色数据访问 |

### 13.2 版本历史

| 版本 | 日期 | 变更 |
|------|------|------|
| v0.1.0 | 2026-09-27 | 初稿（描述与代码当时状态有偏差） |
| v0.2.0 | 2026-09-28 | 重构文档：对照真实代码全面订正；引入状态标记（✅⏸️📋⚠️）；增补目录树、配置说明、状态矩阵、待规范清单；统一表格与命名格式 |
| v0.2.1 | 2026-09-28 | 增补 `src/herb/` 药材业务模块说明（占位目录树、子模块组织约定、挂载提醒） |
| v0.3.0 | 2026-09-29 | 同步「登录 + 拦截器」实现：新增 `src/interceptors/`（认证/权限/响应日志 + ApiError）、Sea-ORM 三实体、真实登录/刷新/登出、内存黑名单、`Rapi` 命名规范化、`serverConfig.rs` 更名 `server_config.rs`、依赖版本与状态矩阵全面订正 |

---

*本文档仅描述项目现状与约定；代码更新后请同步修订本文档。*