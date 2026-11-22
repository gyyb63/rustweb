-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：用户管理扩展表（门店 / 用户扩展信息 / 登录日志）
--
-- 设计约定：
--   1. 不修改 sys_user / sys_role / sys_user_role 三张表的任何结构；
--   2. 全部采用“逻辑外键”，不建立任何物理 FOREIGN KEY 约束；
--   3. 字段命名统一使用 snake_case，避免 Sea-ORM 额外标注；
--   4. 本脚本依赖 sql/user.sql 的种子用户（id = 1..5），请先执行 user.sql；
--   5. 执行方式：mysql -h 127.0.0.1 -u root -p herb < sql/user_manage.sql
--
-- 表间逻辑关联说明（无物理外键）：
--   - sys_store.manager_user_id        -> sys_user.id
--   - sys_user_profile.user_id         -> sys_user.id（一对一）
--   - sys_user_profile.store_id        -> sys_store.id
--   - sys_user_login_log.user_id       -> sys_user.id
--
-- ⚠️ 注意：本脚本会先 DROP 三张扩展表，重复执行会清空已有门店 / 用户档案 /
--    登录日志数据。仅用于初始化或开发环境重置，生产环境请勿直接执行。
-- ============================================================
use herb;

-- 清理顺序与创建顺序相反；新表之间无物理外键，顺序仅用于保持可读性
drop table if exists sys_user_login_log;
drop table if exists sys_user_profile;
drop table if exists sys_store;

-- ============================================================
-- 门店档案表
-- ============================================================
create table sys_store(
    id int auto_increment primary key comment "主键id",
    store_code varchar(30) not null unique comment "门店编码（唯一）",
    store_name varchar(100) not null comment "门店名称",
    address varchar(200) comment "门店地址",
    manager_user_id int comment "店长用户id（逻辑外键->sys_user.id）",
    status int not null default 0 comment "状态（0=启用,1=停用）",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    key idx_store_status (status)
) comment "门店档案表（用户所属门店的数据源）";

-- ============================================================
-- 用户扩展信息表（sys_user 一对一扩展，不改动 sys_user）
-- ============================================================
create table sys_user_profile(
    id int auto_increment primary key comment "主键id",
    user_id int not null comment "用户id（逻辑外键->sys_user.id）",
    store_id int comment "所属门店id（逻辑外键->sys_store.id；NULL=未分配）",
    avatar_url varchar(500) comment "头像URL",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_user_profile_user (user_id),
    key idx_user_profile_store (store_id)
) comment "用户扩展信息表（门店/头像等，SysUser 三表之外）";

-- ============================================================
-- 用户登录日志表（append-only）
--
-- 页面“最近登录”取该用户最近一条 success=1 的 login_time。
-- 日志表只追加，不设 update_time；login_time 兼作记录时间。
-- ============================================================
create table sys_user_login_log(
    id bigint auto_increment primary key comment "主键id",
    user_id int not null comment "用户id（逻辑外键->sys_user.id）",
    username varchar(255) not null comment "登录账号（冗余，便于审计）",
    login_time datetime not null default now() comment "登录时间",
    ip varchar(50) comment "登录IP",
    user_agent varchar(500) comment "客户端标识",
    success int not null default 1 comment "是否成功（0=失败,1=成功）",
    fail_reason varchar(100) comment "失败原因（如 密码错误/账号已停用）",
    key idx_login_log_user_success_time (user_id, success, login_time),
    key idx_login_log_time (login_time)
) comment "用户登录日志表（无物理外键）";

-- ============================================================
-- 种子数据
-- ============================================================

-- 门店（5 条，对应原型页面里的门店选项）
insert into sys_store(id, store_code, store_name, address, manager_user_id, status) values
(1, 'HQ',    '总部',     '总部办公区',     1, 0),
(2, 'HQ_WH', '总部仓库', '总部仓储中心',   2, 0),
(3, 'EAST',  '东城门店', '东城区示范门店', 3, 0),
(4, 'WEST',  '西城门店', '西城区示范门店', 4, 0),
(5, 'SOUTH', '南城门店', '南城区示范门店', 5, 0);

-- 用户扩展信息（与 sql/user.sql 的 5 个种子用户一一对应）
insert into sys_user_profile(id, user_id, store_id, avatar_url) values
(1, 1, 1, 'https://example.com/avatars/admin.png'),
(2, 2, 2, null),
(3, 3, 3, null),
(4, 4, 4, null),
(5, 5, 5, null);

-- 登录日志（5 条成功 + 2 条失败，用于展示“最近登录”）
-- 说明：应用连接会设置 time_zone='+00:00'，以下时间按 UTC 存储；
--       前端按浏览器本地时区展示（东八区会 +8 小时）。
insert into sys_user_login_log(id, user_id, username, login_time, ip, user_agent, success, fail_reason) values
(1, 1, 'admin',    '2026-11-21 08:30:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 1, null),
(2, 2, 'zhangwei', '2026-11-21 07:45:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 1, null),
(3, 3, 'liyue',    '2026-11-21 09:05:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 1, null),
(4, 4, 'wangfang', '2026-11-20 18:20:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 1, null),
(5, 5, 'chenming', '2026-11-19 14:00:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 1, null),
(6, 5, 'chenming', '2026-11-21 09:12:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 0, '账号已停用'),
(7, 2, 'zhangwei', '2026-11-21 07:43:00', '127.0.0.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 0, '密码错误');
