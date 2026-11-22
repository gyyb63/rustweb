-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：熬药记录表（记录 + 明细快照 + 扣库明细）
--
-- 设计约定：
--   1. 全部采用"逻辑外键"，不建立任何物理 FOREIGN KEY 约束；
--   2. 创建熬药记录时必须选定药方，后端从药方明细复制快照，
--      总剂量 = 每份剂量 × 份数，此时不扣库存；
--   3. 确认熬药时按 "有效期最早 -> 入库日期最早" 分配库存批次，
--      按单位换算后扣减 inventory.quantity / available_quantity，
--      并写入 herb_decoction_deduction 作为追溯；
--   4. status：0=待确认, 1=已确认, 2=已取消；
--      待确认可修改/取消/删除，已确认只读（防止重复扣库）；
--   5. 本脚本依赖 sql/formula.sql 与 sql/business.sql，请先执行；
--   6. 可重复执行：建表使用 IF NOT EXISTS，种子数据使用 ON DUPLICATE KEY UPDATE。
--
-- 表间逻辑关联（无物理外键）：
--   herb_decoction.formula_id          -> herb_formula.id
--   herb_decoction_item.decoction_id   -> herb_decoction.id
--   herb_decoction_item.material_id    -> herb_material.id
--   herb_decoction_deduction.decoction_id     -> herb_decoction.id
--   herb_decoction_deduction.decoction_item_id-> herb_decoction_item.id
--   herb_decoction_deduction.material_id      -> herb_material.id
--   herb_decoction_deduction.inventory_id     -> inventory.id
-- ============================================================
use herb;

-- ============================================================
-- 熬药记录主表
-- ============================================================
create table if not exists herb_decoction(
    id int auto_increment primary key comment "主键id",
    decoction_code varchar(30) not null comment "熬药编号（唯一）",
    formula_id int not null comment "药方id（逻辑外键->herb_formula.id）",
    formula_name varchar(50) not null comment "药方名称快照（防止药方改名影响历史）",
    portions int not null default 1 comment "熬药份数（正整数）",
    operator varchar(50) null comment "操作人",
    decoction_times int not null default 1 comment "煎煮次数",
    water_amount decimal(12,3) null comment "加水量（ml）",
    yield_amount decimal(12,3) null comment "取汁量（ml）",
    package_count int not null default 1 comment "包装份数",
    status int not null default 0 comment "状态（0=待确认,1=已确认,2=已取消）",
    confirm_time datetime null comment "确认时间",
    remarks varchar(200) null comment "备注",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_herb_decoction_code (decoction_code),
    key idx_decoction_formula (formula_id),
    key idx_decoction_status (status),
    key idx_decoction_create_time (create_time)
) comment "熬药记录主表（逻辑外键，无物理外键）";

-- ============================================================
-- 熬药明细快照表（创建时从药方复制，不受药方后续修改影响）
-- ============================================================
create table if not exists herb_decoction_item(
    id int auto_increment primary key comment "主键id",
    decoction_id int not null comment "熬药记录id（逻辑外键->herb_decoction.id）",
    material_id int not null comment "药材id（逻辑外键->herb_material.id）",
    material_name varchar(50) null comment "药材名称快照",
    dosage_per_portion decimal(12,3) not null comment "每份剂量（来自药方）",
    total_dosage decimal(12,3) not null comment "总剂量（每份剂量×份数）",
    unit varchar(20) not null default 'g' comment "单位",
    usage_text varchar(200) null comment "特殊煎法",
    sort_no int not null default 0 comment "排序号",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_decoction_material (decoction_id, material_id),
    key idx_decoction_item_material (material_id)
) comment "熬药明细快照表（逻辑外键，无物理外键）";

-- ============================================================
-- 扣库明细表（确认熬药时逐批次写入）
-- ============================================================
create table if not exists herb_decoction_deduction(
    id int auto_increment primary key comment "主键id",
    decoction_id int not null comment "熬药记录id（逻辑外键->herb_decoction.id）",
    decoction_item_id int not null comment "熬药明细id（逻辑外键->herb_decoction_item.id）",
    material_id int not null comment "药材id（逻辑外键->herb_material.id）",
    inventory_id int not null comment "库存记录id（逻辑外键->inventory.id）",
    batch_no varchar(50) not null comment "批次号快照",
    quantity decimal(12,3) not null comment "扣除数量（库存单位）",
    unit varchar(20) not null comment "库存单位",
    create_time datetime not null default now() comment "创建时间",
    unique key uk_decoction_inventory (decoction_id, inventory_id),
    key idx_deduction_decoction (decoction_id),
    key idx_deduction_material (material_id),
    key idx_deduction_inventory (inventory_id)
) comment "熬药扣库明细表（逻辑外键，无物理外键）";

-- ============================================================
-- 种子数据：2 条熬药记录
--
-- 说明：
--   - D001 为待确认（未扣库），D002 为已取消（未扣库）；
--   - 故意不种子化"已确认"记录，避免示例数据与库存数量不一致；
--   - 已确认记录由应用确认操作生成，同时写入扣库明细并扣减库存。
-- ============================================================
insert into herb_decoction
    (id, decoction_code, formula_id, formula_name, portions, operator,
     decoction_times, water_amount, yield_amount, package_count,
     status, confirm_time, remarks)
values
    (1, 'D001', 1, '参芎补气方', 2, '张桂芳',
     2, 1200.000, 400.000, 4, 0, null, '示例：待确认，尚未扣库'),
    (2, 'D002', 3, '银花清热方', 1, '李海涛',
     1, 800.000, 300.000, 2, 2, null, '示例：已取消，未扣库')
on duplicate key update
    formula_id = values(formula_id),
    formula_name = values(formula_name),
    portions = values(portions),
    operator = values(operator),
    decoction_times = values(decoction_times),
    water_amount = values(water_amount),
    yield_amount = values(yield_amount),
    package_count = values(package_count),
    status = values(status),
    confirm_time = values(confirm_time),
    remarks = values(remarks),
    update_time = now();

-- ============================================================
-- 熬药明细快照（D001 = F001 × 2；D002 = F003 × 1）
-- ============================================================
insert into herb_decoction_item
    (id, decoction_id, material_id, material_name, dosage_per_portion,
     total_dosage, unit, usage_text, sort_no)
values
    (1, 1, 1, '人参', 6.000, 12.000, 'g', '另煎兑服', 1),
    (2, 1, 5, '川芎', 9.000, 18.000, 'g', '同煎', 2),
    (3, 1, 3, '枸杞子', 15.000, 30.000, 'g', '同煎', 3),
    (4, 2, 4, '金银花', 12.000, 12.000, 'g', '后下', 1),
    (5, 2, 3, '枸杞子', 10.000, 10.000, 'g', '同煎', 2)
on duplicate key update
    decoction_id = values(decoction_id),
    material_id = values(material_id),
    material_name = values(material_name),
    dosage_per_portion = values(dosage_per_portion),
    total_dosage = values(total_dosage),
    unit = values(unit),
    usage_text = values(usage_text),
    sort_no = values(sort_no),
    update_time = now();

-- ============================================================
-- 扣库明细示例（仅示意结构，不插入种子数据，避免与库存不一致）
-- 确认熬药时由后端在事务内写入：
-- insert into herb_decoction_deduction
--     (decoction_id, decoction_item_id, material_id, inventory_id,
--      batch_no, quantity, unit)
-- values
--     (1, 1, 1, 1, 'BATCH_RS_202608', 0.012, 'kg');
-- ============================================================

-- ============================================================
-- 可选校验：熬药记录与明细/扣库数量
-- ============================================================
-- select
--     d.decoction_code,
--     d.formula_name,
--     d.portions,
--     d.status,
--     count(distinct i.id) as item_count,
--     sum(i.total_dosage) as total_dosage,
--     count(dd.id) as deduction_count
-- from herb_decoction d
-- left join herb_decoction_item i on i.decoction_id = d.id
-- left join herb_decoction_deduction dd on dd.decoction_id = d.id
-- group by d.id, d.decoction_code, d.formula_name, d.portions, d.status
-- order by d.id;
