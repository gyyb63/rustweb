# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

**rustxm** - 中药材管理系统，单仓双模块架构：
- **后端**：Axum 0.8.9 + Sea-ORM 2.0.4 + SQLx/MySQL + Tokio，目录 `src/`
- **前端**：Vue 3 + Vite + Pinia + Element Plus，目录 `web/`

两者**互相独立，无 workspace 统一编排**，需分别执行命令。

## 常用命令

### 后端（根目录执行，需先有可连接的 MySQL）
```bash
cargo check        # 类型检查
cargo run          # 启动后端服务（端口 8080，绑定 127.0.0.1）
cargo test         # 当前无 tests/ 目录，等于空跑
```

### 前端（`web/` 目录执行）
```bash
cd web
pnpm install       # 安装依赖
pnpm dev           # Vite dev server（端口 5173）
pnpm build         # 生产构建
pnpm test          # vitest run（jsdom 环境）
pnpm test:watch    # vitest watch 模式
pnpm test:coverage # 覆盖率报告
pnpm lint          # eslint .
pnpm format        # prettier --write .
```

## 架构与代码结构

### 后端分层（每个业务模块统一）
```
entity.rs      # Sea-ORM 实体，列需显式标注 #[sea_orm(column_name = "camelCase")]
repository.rs  # 数据访问层
model.rs       # DTO / 请求响应模型
service.rs     # 业务逻辑层
handler.rs     # HTTP 处理器，返回 Result<Rapi<T>, ApiError>
mod.rs         # 路由聚合，模块对外唯一入口（routes() 函数）
```

### 关键模块
| 模块 | 说明 |
|------|------|
| `src/lib.rs::run()` | 服务装配唯一入口：配置 → 日志 → DB → 状态 → 路由 → 启动 |
| `src/utils/mod.rs` | `Rapi<T>` 响应构造（`chenggon`/`err`/`err_with_code`）、`AppState`、`TokenBlacklist` |
| `src/interceptors/auth.rs` | `auth_middleware`、`AuthUser`、JWT 提取与解码 |
| `src/interceptors/permission.rs` | `PermissionPolicy` 权限中间件（策略值=角色编码或权限编码） |
| `src/interceptors/error.rs` | `ApiError` 统一错误（From<DbErr> 自动收敛为 500） |
| `src/login/mod.rs` | 认证路由正确叠加范例：内层 permission + 外层 auth（洋葱模型） |
| `src/herb/common.rs` | `PageParams`、`PageResponse`、`IdPath` 通用类型 |
| `src/myconfig/mod.rs` | 配置加载：`config.yml` < `config.{APP_ENV}.yml` < 环境变量（双下划线 `APP__SECTION__KEY`） |

### 前端结构
```
web/src/
├── api/           # axios 封装与接口定义
├── components/    # 通用组件
├── layouts/       # 布局组件
├── router/        # vue-router 配置
├── stores/        # Pinia 状态管理
├── utils/         # 工具函数
├── views/         # 页面组件
└── test/          # vitest 设置
```

## ⚠️ 已验证存在的运行时缺陷（改 herb 前必读）

1. **herb 全部写接口必然 500**：只挂了 `permission_middleware`，未挂 `auth_middleware`。`permission_middleware` 与 handler 要求 `Extension<AuthUser>`，仅 `auth_middleware` 会写入。axum 缺失扩展时返回 `500 + "Missing request extension"`，绕过统一信封。
   - 修法：参考 `login/mod.rs`，先内层挂 permission，再外层挂 auth（执行顺序：auth → permission → handler）。

2. **herb 全部列表接口必然 400**：`common::PageParams` 用 `#[serde(flatten)]` 内嵌进 `*QueryParams`，但 axum `Query` 走 `serde_urlencoded` 不支持 flatten。
   - 实测：`GET /api/herb/origin?page=2&page_size=5` → `400 invalid type: string "2", expected u64`
   - 修法：把 `page`/`page_size` 摊平为 DTO 直接字段。

3. **前端调不到 herb 接口**：`web/vite.config.js` 的 `server.proxy` 只代理了 `/auth`，`/api/herb` 未代理；`request.js` 的 `baseURL` 默认同源。dev 下 herb 请求会 404。

## 本仓库特有约定（与默认不同）

- **成功响应构造叫 `Rapi::chenggon`（拼音）**，无 `Rapi::success`。错误用 `Rapi::err` / `Rapi::err_with_code`。
- 统一信封 `{code, msg, data}`，**HTTP 状态码与 `code` 一致**。
- handler 一律返回 `Result<Rapi<T>, ApiError>`；`ApiError: From<sea_orm::DbErr>` 已自动把 DB 错误收敛为 500，业务层通常直接 `?` 即可。
- 错误枚举固定 `BadRequest/Unauthorized/Forbidden/NotFound/Internal`（400/401/403/404/500），新增错误类型需同时改 `code()` 与 `IntoResponse`。
- 库表驼峰列必须显式标注，否则 Sea-ORM 映射不上：
  ```rust
  #[sea_orm(column_name = "userId")] pub user_id: i32
  ```
- 实体可空列要声明成 `Option<T>`，否则库中 NULL 触发 `Missing value for column`。
- 权限用 `PermissionPolicy(&'static str)` + `middleware::from_fn_with_state`，策略值取角色编码或权限编码；放行条件：`permissions` 含 `*` **或** roles 命中 **或** permissions 命中。
- 权限数据在登录时写入 JWT Claims，请求期不查库。
- 注释与文档注释**一律中文**，模块/结构体/公共方法都要写。

## 配置细节（`src/myconfig/`）

- 分层：`config.yml` < `config.{APP_ENV}.yml` < 环境变量
- **环境变量前缀与路径用双下划线**：`APP__SERVER__PORT`、`APP__DATABASE__MYSQL__PASSWORD`。写成单下划线（`APP_SERVER__PORT`）**静默失效**，不报错。
- `APP_ENV` 默认 `development`；`CONFIG_DIR` 默认 `.`（配置文件必须相对工作目录）。
- `config.yml` 里 `security`、`cors` 两节**未接入** `AppConfig`（字段被注释），改这两节不会有任何效果。
- 各子配置字段私有，只能经 `get_host()` / `get_port()` / `get_secret()` / `get_expire_minutes()` 等访问器读。
- `config.yml` 含明文数据库密码与默认 JWT secret，**勿外传**。

## 认证现状

- `/auth` 已可用：login / refresh / logout / me / admin-only
- 种子账号密码统一 `123456`（bcrypt cost=12），见 `sql/user.sql`
- `admin` 角色 `permissions='*'`；`herb_manager` 角色持有 `herb:manage,category:manage,origin:manage`，是 herb 写接口权限策略的来源。
- **黑名单是内存实现**（`Arc<RwLock<HashSet<String>>>`），重启即清空，登出失效；无 refresh 轮换。

## 数据库

- 建表 + 种子数据：`sql/user.sql`（`sys_user`/`sys_role`/`sys_user_role`）、`sql/herb.sql`（`herb_origin`/`herb_category`/`herb_material`/`herb_origin_material`）。两脚本内均已含 `use herb`。
- 全库采用**逻辑外键**，无物理 `FOREIGN KEY`；关联完整性由应用层校验。
- 手动执行：`mysql -h 127.0.0.1 -u root -p371727 < sql/herb.sql`
- `herb_category.parent_id` 为自关联（`0` = 顶级），层级上限 4 级，`service.rs` 内有深度与循环检测。

## 关键符号速查（按文件定位）

| 位置 | 符号 |
|------|------|
| `src/lib.rs` | `run()` 服务装配 |
| `src/utils/mod.rs` | `Rapi<T>`(`chenggon`/`err`/`err_with_code`)、`TokenBlacklist`、`AppState` |
| `src/utils/jwt.rs` | `Claims`、`TokenType`、`encode_token`、`decode_token` |
| `src/myconfig/mod.rs` | `AppConfig`、`CONFIG`、`get_config()` |
| `src/interceptors/error.rs` | `ApiError`（`code()`/`msg()`/`to_raphi()`/`From<DbErr>`） |
| `src/interceptors/auth.rs` | `AuthUser`、`extract_bearer_token`、`auth_middleware` |
| `src/interceptors/permission.rs` | `PermissionPolicy`、`permission_middleware` |
| `src/login/mod.rs` | `routes()` 三组路由（公开/受保护/权限）—— 权限+认证叠加的正确范例 |
| `src/herb/common.rs` | `PageParams`、`PageResponse`、`IdPath` |

## 仓库现状提示

- 无 CI 配置、无 `http/*.http` 测试文件、无 `opencode.json`
- 无 `tower`/`tower-http` 依赖（写测试时不要假设能用 `ServiceExt::oneshot`）
- 遗留演示代码与拼音命名仍在：`lib.rs::imagea1`、`service::{kaishi, chuli}`、`utils::mod::Rapi::chenggon`（后者已被全量使用，改名影响面大）