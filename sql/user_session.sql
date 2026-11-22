-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：账号会话表（登录互斥）
--
-- 设计约定：
--   1. 全部采用"逻辑外键"，不建立任何物理 FOREIGN KEY 约束；
--   2. user_id 为唯一键：一个账号最多只有一条有效会话，
--      新登录用 INSERT ... ON DUPLICATE KEY UPDATE 覆盖旧会话，
--      实现"后登录踢掉先登录"；
--   3. session_id 为 UUID v4，同时写入 access/refresh 令牌的 sid 声明，
--      中间件比对不匹配即判定"账号已在其他设备登录"；
--   4. expire_time 由后端按 JWT refresh 有效期计算后写入，
--      不在此处设固定默认值，避免与配置漂移；
--   5. 可重复执行：建表使用 IF NOT EXISTS；
--   6. 本表存放运行时会话状态，默认不插入种子数据。
--
-- 表间逻辑关联（无物理外键）：
--   sys_user_session.user_id -> sys_user.id
-- ============================================================
use herb;

-- ============================================================
-- 账号会话表
-- ============================================================
create table if not exists sys_user_session(
    id int auto_increment primary key comment "主键id",
    user_id int not null comment "用户id（逻辑外键->sys_user.id）",
    session_id varchar(64) not null comment "会话ID（UUID v4，对应JWT的sid声明）",
    login_time datetime not null default now() comment "本次登录时间",
    expire_time datetime not null comment "会话过期时间（由后端按refresh令牌有效期计算）",
    login_ip varchar(64) null comment "登录IP",
    user_agent varchar(255) null comment "登录客户端标识",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_user_session_user_id (user_id),
    key idx_user_session_expire (expire_time)
) comment "账号会话表（登录互斥，逻辑外键无物理外键）";

-- ============================================================
-- 示例数据（默认不执行，仅供手工验证会话结构时参考）
-- 真实会话由后端登录接口写入；示例中的 user_id=1 对应 admin。
-- ============================================================
-- insert into sys_user_session
--     (user_id, session_id, login_time, expire_time, login_ip, user_agent)
-- values
--     (1, 'e7f2a1b0c3d44f8e9a6b1c2d3e4f5a6b', now(), date_add(now(), interval 7 day), '127.0.0.1', 'smoke-test')
-- on duplicate key update
--     session_id = values(session_id),
--     login_time = values(login_time),
--     expire_time = values(expire_time),
--     login_ip = values(login_ip),
--     user_agent = values(user_agent),
--     update_time = now();

-- ============================================================
-- 可选校验：查看当前会话（正常运行时应为每个已登录账号一行）
-- ============================================================
-- select s.user_id, u.username, s.session_id, s.login_time, s.expire_time, s.login_ip
-- from sys_user_session s
-- left join sys_user u on u.id = s.user_id
-- order by s.login_time desc;
