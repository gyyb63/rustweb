-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：单位换算规则表（药方剂量 -> 库存单位）
--
-- 设计约定：
--   1. 全部采用"逻辑外键"，不建立任何物理 FOREIGN KEY 约束；
--   2. material_id = 0 表示全局规则；>0 表示仅对该药材生效（优先级高于全局）；
--   3. factor 含义：1 from_unit = factor to_unit，例如 1 钱 = 5 g；
--   4. 换算允许经中转单位多跳完成（如 钱 -> g -> kg）；
--   5. 本脚本依赖 sql/herb.sql 的药材种子数据（id = 1..5），请先执行；
--   6. 可重复执行：建表使用 IF NOT EXISTS，种子数据使用 ON DUPLICATE KEY UPDATE。
--
-- 表间逻辑关联（无物理外键）：
--   herb_unit_conversion.material_id -> herb_material.id（0=全局）
-- ============================================================
use herb;

-- ============================================================
-- 单位换算规则表
-- ============================================================
create table if not exists herb_unit_conversion(
    id int auto_increment primary key comment "主键id",
    material_id int not null default 0 comment "药材id（0=全局规则；逻辑外键->herb_material.id）",
    from_unit varchar(20) not null comment "源单位",
    to_unit varchar(20) not null comment "目标单位",
    factor decimal(20,10) not null comment "换算系数：1 源单位 = factor 目标单位",
    remarks varchar(200) null comment "备注",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_unit_conversion (material_id, from_unit, to_unit),
    key idx_unit_conversion_from (from_unit),
    key idx_unit_conversion_to (to_unit)
) comment "单位换算规则表（逻辑外键，无物理外键）";

-- ============================================================
-- 种子数据：全局重量换算（现代中药常用标准）
--   1斤 = 500g，1两 = 50g，1钱 = 5g，1分 = 0.5g
-- ============================================================
insert into herb_unit_conversion
    (id, material_id, from_unit, to_unit, factor, remarks)
values
    (1, 0, 'g', 'g', 1.0000000000, '同单位兜底规则'),
    (2, 0, 'kg', 'g', 1000.0000000000, '千克 -> 克'),
    (3, 0, 'g', 'kg', 0.0010000000, '克 -> 千克'),
    (4, 0, 'mg', 'g', 0.0010000000, '毫克 -> 克'),
    (5, 0, 'g', 'mg', 1000.0000000000, '克 -> 毫克'),
    (6, 0, '克', 'g', 1.0000000000, '中文单位：克'),
    (7, 0, '千克', 'g', 1000.0000000000, '中文单位：千克'),
    (8, 0, '公斤', 'g', 1000.0000000000, '中文单位：公斤'),
    (9, 0, '斤', 'g', 500.0000000000, '现代制：1斤=500g'),
    (10, 0, '两', 'g', 50.0000000000, '现代制：1两=50g'),
    (11, 0, '钱', 'g', 5.0000000000, '现代制：1钱=5g'),
    (12, 0, '分', 'g', 0.5000000000, '现代制：1分=0.5g'),
    (13, 0, '斤', 'kg', 0.5000000000, '斤 -> 千克'),
    (14, 0, '两', 'kg', 0.0500000000, '两 -> 千克'),
    (15, 0, '钱', 'kg', 0.0050000000, '钱 -> 千克')
on duplicate key update
    factor = values(factor),
    remarks = values(remarks),
    update_time = now();

-- ============================================================
-- 种子数据：药材专用规则（示例，可按实际重量修改）
--   5=川芎：1片约 3g
--   3=枸杞子：1粒约 0.05g
-- ============================================================
insert into herb_unit_conversion
    (id, material_id, from_unit, to_unit, factor, remarks)
values
    (101, 5, '片', 'g', 3.0000000000, '川芎：1片约3g（示例，按实际修改）'),
    (102, 5, 'g', '片', 0.3333333333, '川芎：1g约0.3333片（示例）'),
    (103, 3, '粒', 'g', 0.0500000000, '枸杞子：1粒约0.05g（示例，按实际修改）'),
    (104, 3, 'g', '粒', 20.0000000000, '枸杞子：1g约20粒（示例）')
on duplicate key update
    factor = values(factor),
    remarks = values(remarks),
    update_time = now();

-- ============================================================
-- 可选校验：查看全局规则与药材专用规则
-- ============================================================
-- select
--     id, material_id, from_unit, to_unit, factor, remarks
-- from herb_unit_conversion
-- order by material_id, from_unit, to_unit;
