# AGENTS.md - rustxm (中药材管理系统)

## 项目概览
- **架构**: Rust/Axum 后端 + Vue 3 前端（单仓双模块）
- **后端**: Axum 0.8.9 + Sea-ORM 2.0.4 + SQLx (MySQL) + Tokio
- **前端**: Vue 3.5 + Vite 8 + Pinia 4 + Element Plus + Vitest
- **配置**: `config` crate (YAML) + `once_cell::sync::Lazy` 单例
- **认证**: JWT (jsonwebtoken HS256) + bcrypt 密码哈希
- **入口**: `src/main.rs` → `rustxm::run()` (在 `src/lib.rs`)

## 关键命令

### 后端
```bash
cargo check          # 构建检查
cargo run            # 运行 (需 MySQL 在 3306 可连接，默认端口 8080)
cargo test           # 测试 (目前无 tests/ 目录)
```

### 前端
```bash
cd web
pnpm install         # 安装依赖
pnpm dev             # 开发服务器 (Vite, 端口 5173)
pnpm build           # 生产构建
pnpm test            # 单元测试
pnpm lint            # ESLint 检查
pnpm format          # Prettier 格式化
```

## 运行前提
**MySQL 必须先启动并可连接**，否则 `cargo run` 会因数据库连接超时 panic：
```
Failed to connect to database: Conn(SqlxError(PoolTimedOut))
```
检查: `mysql -h 127.0.0.1 -u root -p371727`
建库并初始化: `mysql -h 127.0.0.1 -u root -p371727 < sql/user.sql && mysql ... < sql/herb.sql`

## 配置加载 (src/myconfig/mod.rs)
- 基础文件: `config.yml` (工作目录)
- 环境覆盖: `config.{APP_ENV}.yml` (如 `config.production.yml`)
- 环境变量: `APP__<SECTION>__<KEY>` (双下划线，如 `APP__DATABASE__MYSQL__PASSWORD`)
- 优先级: base < env-file < env-vars
- 访问: `myconfig::get_config()` 返回 `&'static AppConfig`
- **注意**: `AppConfig` 中 `security`、`cors` 字段被注释未启用

## 当前代码状态
- ✅ 数据库连接已启用 (`lib.rs` line 27-30)
- ✅ 认证路由已挂载 (`/auth/*`)
- ✅ 拦截器: 认证、权限 (RBAC)、响应日志
- 📋 药材业务模块 (`src/herb/`) 为占位目录，未在 `lib.rs` 声明

## 后端模块结构
```
src/
├── main.rs                      # 程序入口
├── lib.rs                       # 库入口：配置/日志/DB/AppState/路由装配
├── interceptors/                # 横切关注点
│   ├── auth.rs                  # 认证拦截器 (Bearer+黑名单+解码)
│   ├── permission.rs            # 权限拦截器 (RBAC, 读 JWT Claims)
│   ├── error.rs                 # 统一错误 ApiError + IntoResponse
│   └── response.rs              # 响应日志拦截器
├── myconfig/                    # 配置管理
│   ├── mod.rs                   # AppConfig + 单例 + get_config()
│   ├── server_config.rs         # ServerConfig (私有字段，用 get_host/get_port)
│   ├── dbconfig.rs              # DatabaseConfig/MysqlConfig
│   ├── jwtconfig.rs             # JwtConfig
│   └── logconfig.rs             # LoggingConfig + init()
├── login/                       # 认证模块 (/auth 前缀)
│   ├── mod.rs                   # routes() 三组路由+拦截器挂载
│   ├── model.rs                 # DTO (LoginRequest, AuthResponse 等)
│   ├── entity.rs                # Sea-ORM 实体 (sys_user/sys_role/sys_user_role)
│   ├── repository.rs            # UserRepository (查询+角色联查)
│   ├── service.rs               # 登录/刷新/登出业务 (bcrypt+JWT)
│   └── handler.rs               # 5 个 handler
└── utils/                       # 私有工具模块
    ├── mod.rs                   # Rapi<T> 统一响应、TokenBlacklist、AppState
    └── jwt.rs                   # Claims/TokenType/encode/decode
```

## 认证路由 (挂载在 `/auth`)
| 方法 | 路径 | 拦截器 | 说明 |
|------|------|--------|------|
| POST | /login | 全局日志 | 登录，返回 access+refresh token |
| POST | /refresh | 全局日志 | 刷新 access token (校验类型/黑名单/用户状态) |
| POST | /logout | 认证+全局日志 | 登出 (令牌入内存黑名单) |
| GET  | /me | 认证+全局日志 | 当前用户信息 |
| GET  | /admin-only | 认证+权限(admin)+全局日志 | RBAC 演示端点 |

## HTTP 测试文件
- `http/auth_test.http` - VS Code REST Client，**端口写死 8000**
- `http/login.http` - 简单版
- **实际后端端口: 8080** (见 `config.yml:server.port`)

## 常见坑
1. **端口不匹配** - 后端 8080，测试文件用 8000，前端 Vite 5173
2. **数据库未启动** - 服务启动即连 DB，失败直接 panic
3. **Axum 版本锁定** - `axum = "=0.8.9"` (避免 breaking changes)
4. **字段私有** - `ServerConfig` 用 `get_host()`/`get_port()` 访问
5. **环境变量格式** - 必须用双下划线 `APP__SECTION__KEY`，单下划线不生效
6. **config.yml 含明文密码** - 注意勿提交公开仓库
7. **内存黑名单** - 重启清空，登出令牌失效需重新登录

## 环境变量示例
```bash
# 覆盖数据库连接
APP__DATABASE__MYSQL__PASSWORD="newpass" cargo run

# 切换环境配置文件
APP_ENV=production CONFIG_DIR=/etc/myapp cargo run

# 修改日志格式为 JSON
APP__LOGGING__LOG_FORMAT=json cargo run
```

## 前端关键点
- **路由守卫**: `web/src/router/index.js` - 登录态恢复、角色校验、重定向
- **状态管理**: `web/src/stores/auth.js` - Pinia store，含 `fetchMe()` 恢复登录态
- **API 请求**: `web/src/api/` - axios 封装，自动携带 token
- **组件懒加载**: 路由级代码分割

## 待实现/已知 TODO
- Redis 替代内存 Token 黑名单 (logout, auth_middleware)
- 启用完整配置结构体 (security, cors)
- 后端测试用例 (目前无 tests/ 目录)
- 药材业务模块 (档案、分类、产地、库存、入出库)
- 权限系统增强 (资源级授权、权限缓存)
- 统一错误响应格式与 `apifox-openapi.json` 契约

## 关键文件速查
| 文件 | 作用 |
|------|------|
| `src/lib.rs` | `run()` 服务装配启动 |
| `src/myconfig/mod.rs` | `AppConfig`/`CONFIG`/`get_config()` |
| `src/utils/mod.rs` | `Rapi<T>`/`TokenBlacklist`/`AppState` |
| `src/utils/jwt.rs` | `Claims`/`TokenType`/`encode_token`/`decode_token` |
| `src/interceptors/error.rs` | `ApiError` 统一错误 |
| `src/interceptors/auth.rs` | `AuthUser`/`auth_middleware` |
| `src/interceptors/permission.rs` | `PermissionPolicy`/`permission_middleware` |
| `src/login/mod.rs` | `/auth` 路由聚合 |
| `src/login/service.rs` | `login_service`/`refresh_service`/`logout_service` |
| `sql/user.sql` | 用户/角色表建表+种子数据 (密码均 123456) |
| `sql/herb.sql` | 药材/分类/产地表建表+种子数据 |