-- Active: 1789960560307@@127.0.0.1@3306@herb


use herb;


-- 用户表
drop table if exists sys_user;
create table sys_user(
    id int auto_increment primary key comment "主键id",
    username varchar(255) not null unique comment "用户名唯一",
    password varchar(255) not null comment "密码(bcrypt哈希)",
    email varchar(255) unique comment "邮箱",
    phone varchar(20) unique comment "手机号",
    status int default 1 comment "状态,1=正常,其他=禁用",
    name varchar(255) comment "真实姓名",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() on update now() comment "更新时间"
)comment "用户表";


-- 角色表
drop table if exists sys_role;
create table sys_role(
    id int auto_increment primary key comment "主键id",
    roleCode varchar(50) unique comment "角色编码",
    roleName varchar(50) comment  "角色名称",
    description varchar(200) comment "角色描述",
    permissions varchar(500) default '' comment "权限编码，逗号分隔",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间"
)comment "角色表";

-- 用户角色表
drop table if exists sys_user_role;
create table sys_user_role(
    id int auto_increment primary key comment "主键id",
    userId int comment "用户id",
    roleId int comment "角色id",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    unique key uk_user_role (userId, roleId)
)comment "用户角色表";

-- ============================================================
-- 种子数据（示例数据）
-- 约定：所有示例账号的原始密码统一为 123456；password 字段存储其 bcrypt 哈希
--      （bcrypt 每次加盐随机，同一明文对应互不相同的哈希，均可用 123456 登录验证）。
-- 哈希由项目 utils/hashpass.py（bcrypt cost=12）生成，并已逐一通过 checkpass 校验。
-- ============================================================

-- 角色：admin(*)=全量权限；herb_manager 为业务域示例角色
insert into sys_role(id, roleCode, roleName, description, permissions) values
(1, 'admin', '超级管理员', '内置角色，拥有全部权限，不可删除', '*'),
(2, 'user', '普通用户', '默认注册用户角色', ''),
(3, 'herb_manager', '中药管理专员', '负责中药、分类与产地域数据维护', 'herb:manage,category:manage,origin:manage');

-- 用户：5 条完整示例记录，password 均为 123456 的 bcrypt 哈希
insert into sys_user(id, username, password, email, phone, status, name, create_time, update_time) values
(1, 'admin', '$2b$12$G0teg5PyoArgwf.lQp90Mu7Gp7rPwBU3.Ngbuvmmdm0I5EPSAA5I.', 'admin@herb.com', '13800000001', 1, '超级管理员', '2026-08-01 09:00:00', '2026-08-01 09:00:00'),
(2, 'zhangwei', '$2b$12$jSRYvuROwYQO9sjwrPLr5uLXMPjkm0DCUcNPzIVJtcNYF9RPuDv6e', 'zhangwei@herb.com', '13800000002', 1, '张伟', '2026-08-03 10:30:00', '2026-08-03 10:30:00'),
(3, 'liyue', '$2b$12$WRdYWRZ.uDDnXUANU26n7.Ljj/gqjJfDKWbShQQ4RpoXsJ9PgQZMS', 'liyue@herb.com', '13800000003', 1, '李悦', '2026-08-05 14:20:00', '2026-08-05 14:20:00'),
(4, 'wangfang', '$2b$12$KZVbsjo6K4bGGtGTE7engulzG7eC9KxIbAxcxKMXN0us2dyO7V23m', 'wangfang@herb.com', '13800000004', 1, '王芳', '2026-08-10 11:00:00', '2026-08-10 11:00:00'),
(5, 'chenming', '$2b$12$364We171fhJOSmbhUJm/lehjysdEOIgz1itGjPo.ioOErtdftjD4S', 'chenming@herb.com', '13800000005', 0, '陈明', '2026-08-12 16:45:00', '2026-08-12 16:45:00');

-- 用户角色关联：admin->admin；zhangwei/wangfang/chenming->user；liyue->herb_manager
insert into sys_user_role(userId, roleId) values
(1, 1),
(2, 2),
(3, 3),
(4, 2),
(5, 2);