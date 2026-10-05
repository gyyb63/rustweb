# AGENTS.md - rustxm (中药材管理系统)

## 项目构成
单仓两块，**互相独立、无 workspace 统一编排**，需分别执行命令。

| | 后端 | 前端 |
|---|---|---|
| 目录 | 仓库根 `src/` | `web/` |
| 技术栈 | Axum 0.8.9 + Sea-ORM 2.0.4 + SQLx/MySQL + Tokio | Vue 3 + Vite + Pinia + Element Plus |
| 入口 | `src/main.rs` → `rustxm::run()` (`src/lib.rs`) | `web/src/main.js` |
| 端口 | 8080（`config.yml:server.port`，绑 `127.0.0.1`） | 5173 |

## 命令
```bash
# 后端（必须先有可连接的 MySQL，否则启动 panic）
cargo check
cargo run
cargo test          # 当前无 tests/ 目录，等于空跑

# 前端
cd web
pnpm install
pnpm dev            # Vite dev server
pnpm build
pnpm test           # vitest run（jsdom，setup: src/test/setup.js）
pnpm test:watch
pnpm lint           # eslint .
pnpm format         # prettier --write .
```

仓库**没有** CI 配置、**没有** `http/*.http` 测试文件、**没有** `opencode.json`、**没有** `tower`/`tower-http` 依赖（写测试时不要假设能用 `ServiceExt::oneshot`）。

## 启动链路（`src/lib.rs::run`，唯一装配点）
```
get_config() → logging.init() → Database::connect(mysql url) → AppState{db, token_blacklist}
→ Router: nest("/auth", login::routes) + nest("/api/herb", herb::routes)
→ layer(request_logger) → bind(host:port) → axum::serve
```
- `Database::connect` 失败即 `panic`，没有降级或重试。
- **全局只挂了 `request_logger`**。认证不是全局中间件，必须逐路由组显式挂载。

## ⚠️ 已验证存在的运行时缺陷（改 herb 前先读）

这三点均经源码/实测确认，**不要当成可用接口来联调**：

1. **herb 全部写接口必然 500**。`src/herb/*/mod.rs` 只挂了 `permission_middleware`，从未挂 `auth_middleware`（`grep auth_middleware src/herb` 无结果）。而 `permission_middleware` 与 handler 都要求 `Extension<AuthUser>`，该扩展只有 `auth_middleware` 会写入。axum 对缺失扩展的拒绝是 `#[status = INTERNAL_SERVER_ERROR]` + 纯文本 body `"Missing request extension"`（见 axum-0.8.9 `src/extract/rejection.rs:42`），**绕过 `{code,msg,data}` 统一信封**。
   正确挂法见 `login/mod.rs`：先挂内层 permission，再挂外层 auth（洋葱模型，实际执行 auth → permission → handler）。

2. **herb 全部列表接口必然 400**。`common::PageParams` 被 `#[serde(flatten)]` 内嵌进各 `*QueryParams`，而 axum `Query` 走 `serde_urlencoded`，不支持 flatten。实测：
   `GET /api/herb/origin?page=2&page_size=5` → `400 Failed to deserialize query string: invalid type: string "2", expected u64`
   影响 `origin` / `category` / `material` / `origin-material` 四个列表接口。修法：把 `page`/`page_size` 摊平为 DTO 的直接字段，不用嵌套结构体。

3. **前端调不到 herb 接口**。`web/vite.config.js` 的 `server.proxy` 只代理了 `'/auth'` → `127.0.0.1:8080`，`/api/herb` 未代理；`web/src/api/request.js` 的 `baseURL` 取 `VITE_API_BASE_URL || ''`（默认同源）。dev 下 herb 请求会 404。

## 本仓库特有的约定（与默认不同，容易写错）

- **成功响应构造叫 `Rapi::chenggon`（拼音）**，没有 `Rapi::success`。错误用 `Rapi::err` / `Rapi::err_with_code`。
- 统一信封 `{code, msg, data}`，且 **HTTP 状态码与 `code` 一致**。
- handler 一律返回 `Result<Rapi<T>, ApiError>`；`ApiError: From<sea_orm::DbErr>` 已自动把 DB 错误收敛为 500，业务层通常直接 `?` 即可。
- 错误枚举固定 `BadRequest/Unauthorized/Forbidden/NotFound/Internal`（400/401/403/404/500），新增错误类型需同时改 `code()` 与 `IntoResponse`。
- 业务模块统一分层：`entity.rs` / `repository.rs` / `model.rs` / `service.rs` / `handler.rs` / `mod.rs`（`mod.rs` 只做路由聚合，是模块对外唯一入口）。
- 注释与文档注释**一律中文**，模块/结构体/公共方法都要写。
- 库表驼峰列必须显式标注，否则 Sea-ORM 映射不上：
  `#[sea_orm(column_name = "userId")] pub user_id: i32`
  （对照 `login/entity.rs` 的 `sys_user_role`、`sys_role.roleCode`）
- 实体可空列要声明成 `Option<T>`，否则库中 NULL 会触发 `Missing value for column`。
- 权限用 `PermissionPolicy(&'static str)` + `middleware::from_fn_with_state`，策略值取角色编码或权限编码；放行条件是 `permissions` 含 `*` **或** roles 命中 **或** permissions 命中。
- 权限数据在登录时写入 JWT Claims，请求期不查库。

## 配置（`src/myconfig/`）
- 分层：`config.yml` < `config.{APP_ENV}.yml` < 环境变量。
- **环境变量前缀与路径用双下划线**：`APP__SERVER__PORT`、`APP__DATABASE__MYSQL__PASSWORD`。写成单下划线（`APP_SERVER__PORT`）**静默失效**，不报错。
- `APP_ENV` 默认 `development`；`CONFIG_DIR` 默认 `.`（配置文件必须相对工作目录）。
- `config.yml` 里 `security`、`cors` 两节**未接入** `AppConfig`（字段被注释），改这两节不会有任何效果。
- 各子配置字段私有，只能经 `get_host()` / `get_port()` / `get_secret()` / `get_expire_minutes()` 等访问器读。
- `config.yml` 含明文数据库密码与默认 JWT secret，勿外传。

## 认证现状
`/auth` 已可用：login / refresh / logout / me / admin-only。
- 种子账号密码统一 `123456`（bcrypt cost=12），见 `sql/user.sql`。
- `admin` 角色 `permissions='*'`；`herb_manager` 角色持有 `herb:manage,category:manage,origin:manage`，是 herb 写接口权限策略的来源。
- **黑名单是内存实现**（`Arc<RwLock<HashSet<String>>>`），重启即清空，登出失效；无 refresh 轮换。
- 遗留演示代码与拼音命名仍在 `lib.rs::imagea1`、`service::{kaishi, chuli}`、`utils::mod::Rapi::chenggon`（后者已被全量使用，改名影响面大）。

## 数据库
- 建表 + 种子数据：`sql/user.sql`（`sys_user`/`sys_role`/`sys_user_role`）、`sql/herb.sql`（`herb_origin`/`herb_category`/`herb_material`/`herb_origin_material`）。两脚本内均已含 `use herb`。
- 全库采用**逻辑外键**，无物理 `FOREIGN KEY`；关联完整性由应用层校验。
- 手动执行：`mysql -h 127.0.0.1 -u root -p371727 < sql/herb.sql`
- `herb_category.parent_id` 为自关联（`0` = 顶级），层级上限 4 级，`service.rs` 内有深度与循环检测。

## 关键符号速查（按文件定位，勿依赖行号）
| 位置 | 符号 |
|---|---|
| `src/lib.rs` | `run()` 服务装配 |
| `src/utils/mod.rs` | `Rapi<T>`(`chenggon`/`err`/`err_with_code`)、`TokenBlacklist`、`AppState` |
| `src/utils/jwt.rs` | `Claims`、`TokenType`、`encode_token`、`decode_token` |
| `src/myconfig/mod.rs` | `AppConfig`、`CONFIG`、`get_config()` |
| `src/interceptors/error.rs` | `ApiError`（`code()`/`msg()`/`to_raphi()`/`From<DbErr>`） |
| `src/interceptors/auth.rs` | `AuthUser`、`extract_bearer_token`、`auth_middleware` |
| `src/interceptors/permission.rs` | `PermissionPolicy`、`permission_middleware` |
| `src/login/mod.rs` | `routes()` 三组路由（公开/受保护/权限）—— 权限+认证叠加的正确范例 |
| `src/herb/common.rs` | `PageParams`、`PageResponse`、`IdPath` |
