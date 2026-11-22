-- Active: 1789960560307@@127.0.0.1@3306@mysql
-- ============================================================
-- herb 数据库：药方模板表（药方主表 + 药方明细表）
--
-- 设计约定：
--   1. 全部采用"逻辑外键"，不建立任何物理 FOREIGN KEY 约束；
--   2. 药方是可复用模板：明细只定义"每份剂量"，不含单价、不涉及患者；
--   3. 熬药时按份数复制明细快照，再按单位换算从库存扣除；
--   4. status：0=启用，1=停用；
--   5. 本脚本依赖 sql/herb.sql 与 sql/unit_conversion.sql，请先执行；
--   6. 可重复执行：建表使用 IF NOT EXISTS，种子数据使用 ON DUPLICATE KEY UPDATE。
--
-- 表间逻辑关联（无物理外键）：
--   herb_formula_item.formula_id  -> herb_formula.id
--   herb_formula_item.material_id -> herb_material.id
--   herb_decoction.formula_id     -> herb_formula.id（见 sql/decoction.sql）
-- ============================================================
use herb;

-- ============================================================
-- 药方主表
-- ============================================================
create table if not exists herb_formula(
    id int auto_increment primary key comment "主键id",
    formula_code varchar(30) not null comment "药方编号（唯一）",
    formula_name varchar(50) not null comment "药方名称",
    alias varchar(100) null comment "别名",
    efficacy varchar(200) null comment "功效",
    usage_dosage varchar(200) null comment "用法用量（煎服方法）",
    contraindication varchar(200) null comment "禁忌",
    remarks varchar(200) null comment "备注",
    status int not null default 0 comment "状态（0=启用,1=停用）",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_herb_formula_code (formula_code),
    key idx_herb_formula_status (status),
    key idx_herb_formula_name (formula_name)
) comment "药方模板主表（逻辑外键，无物理外键）";

-- ============================================================
-- 药方明细表
-- ============================================================
create table if not exists herb_formula_item(
    id int auto_increment primary key comment "主键id",
    formula_id int not null comment "药方id（逻辑外键->herb_formula.id）",
    material_id int not null comment "药材id（逻辑外键->herb_material.id）",
    dosage decimal(12,3) not null comment "每份剂量",
    unit varchar(20) not null default 'g' comment "单位（需存在换算规则）",
    usage_text varchar(200) null comment "特殊煎法（先煎/后下/另煎等）",
    sort_no int not null default 0 comment "排序号",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_formula_material (formula_id, material_id),
    key idx_formula_item_material (material_id)
) comment "药方明细表（逻辑外键，无物理外键）";

-- ============================================================
-- 种子数据：4 张示例药方
-- 药材 id 对应 sql/herb.sql：
--   1=人参, 2=三七, 3=枸杞子, 4=金银花, 5=川芎
-- 单位示例：
--   F001 用 g；F002 用钱（1钱=5g，验证全局换算）；
--   F004 用片（川芎专用规则 1片=3g，验证药材专用换算）。
-- ============================================================
insert into herb_formula
    (id, formula_code, formula_name, alias, efficacy, usage_dosage,
     contraindication, remarks, status)
values
    (1, 'F001', '参芎补气方', '参芎汤', '补气活血',
     '每日1剂，水煎分2次温服', '孕妇慎用', '示例药方：常规克单位', 0),
    (2, 'F002', '三七化瘀方', '化瘀汤', '活血化瘀',
     '研粉冲服或水煎', '孕妇忌用', '示例药方：使用钱单位，验证换算', 0),
    (3, 'F003', '银花清热方', '清热饮', '清热解毒',
     '后下，水煎分2次温服', '脾胃虚寒者慎用', '示例药方：清热类', 0),
    (4, 'F004', '杞芎片剂方', null, '养血明目',
     '水煎温服', null, '示例药方：使用片单位，已停用', 1)
on duplicate key update
    formula_name = values(formula_name),
    alias = values(alias),
    efficacy = values(efficacy),
    usage_dosage = values(usage_dosage),
    contraindication = values(contraindication),
    remarks = values(remarks),
    status = values(status),
    update_time = now();

-- ============================================================
-- 药方明细（10 条）
-- ============================================================
insert into herb_formula_item
    (id, formula_id, material_id, dosage, unit, usage_text, sort_no)
values
    -- F001：人参 6g + 川芎 9g + 枸杞子 15g
    (1, 1, 1, 6.000, 'g', '另煎兑服', 1),
    (2, 1, 5, 9.000, 'g', '同煎', 2),
    (3, 1, 3, 15.000, 'g', '同煎', 3),

    -- F002：三七 2钱(=10g) + 川芎 3钱(=15g)
    (4, 2, 2, 2.000, '钱', '研粉冲服', 1),
    (5, 2, 5, 3.000, '钱', '同煎', 2),

    -- F003：金银花 12g + 枸杞子 10g
    (6, 3, 4, 12.000, 'g', '后下', 1),
    (7, 3, 3, 10.000, 'g', '同煎', 2),

    -- F004：川芎 6片(=18g) + 枸杞子 20g
    (8, 4, 5, 6.000, '片', '同煎', 1),
    (9, 4, 3, 20.000, 'g', '同煎', 2)
on duplicate key update
    formula_id = values(formula_id),
    material_id = values(material_id),
    dosage = values(dosage),
    unit = values(unit),
    usage_text = values(usage_text),
    sort_no = values(sort_no),
    update_time = now();

-- ============================================================
-- 可选校验：查看药方与明细
-- ============================================================
-- select
--     f.formula_code,
--     f.formula_name,
--     f.status,
--     count(i.id) as item_count,
--     group_concat(concat(m.material_name, ' ', i.dosage, i.unit) order by i.sort_no) as items
-- from herb_formula f
-- left join herb_formula_item i on i.formula_id = f.id
-- left join herb_material m on m.id = i.material_id
-- group by f.id, f.formula_code, f.formula_name, f.status
-- order by f.id;
