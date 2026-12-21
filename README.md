# rustweb · 本草云（中药材管理系统）

基于 Rust Axum + Sea-ORM 与 Vue 3 + TypeScript 的全栈中药材管理系统，覆盖药材主数据、采购销售、库存质检、批次溯源、处方调剂、药方模板、熬药扣库与单位换算等业务。

## 项目结构

| 目录         | 说明                                                         |
| ---------- | ---------------------------------------------------------- |
| `houduan/` | 后端（Axum 0.8.9 + Sea-ORM 2.0.4 + MySQL + Tokio），独立 Cargo 工程 |
| `web/`     | 前端（Vue 3 + Vite + TypeScript + Element Plus）               |
| `sql/`     | 数据库导出脚本 `herb_remote.sql`（28 张表；会话表需按运维文档补建）               |
| `本地文档/`    | 毕业设计文档与运维手册（含 `数据库导出.md`、`完成进度.md`）                        |
| `docaxum/` | Axum 框架学习笔记                                                |

更详细的架构与约定见 [AGENTS.md](AGENTS.md)、[CLAUDE.md](CLAUDE.md)、[PROJECT\_STRUCTURE.md](PROJECT_STRUCTURE.md)。

## 快速启动

### 后端（`houduan/`）

```bash
cd houduan
cargo check
cargo run          # 端口 8080，需先有可连接的 MySQL（herb 库）
cargo test         # 22 个单元测试
```

### 前端（`web/`）

```bash
cd web
pnpm install
pnpm dev           # 端口 5173，代理 /auth、/api 到后端 8080
pnpm build
pnpm type-check
```

## 生产部署

远程部署使用 `deploy.sh` 或手动 `docker run` 启动三个容器（后端 `houduan:latest`、前端 `qianduan:latest`、数据库 `mysql-herb`），同在 `rustxm-net` 网络。数据库导入与会话表补建步骤见 [本地文档/数据库导出.md](本地文档/数据库导出.md)。

> ⚠️ 生产环境必须通过 `APP__JWT__SECRET` 注入 ≥32 字节随机密钥；数据库密码与默认 JWT 密钥在 `houduan/config.yml.bak` 中为明文，请勿外传。

## 默认账号

密码统一 `123456`（bcrypt cost=12）。含管理员 `admin`（`permissions='*`）、药材管理员 `herb_manager`，以及演示用户 `zhaolang`、`zhouxin`、`fangmeng`，角色均为普通用户 `user`。

> 登录互斥：同一账号后登录会踢掉先登录的设备；换 JWT 密钥会使所有旧 token 失效，需重新登录。
