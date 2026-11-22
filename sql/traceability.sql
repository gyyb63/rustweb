-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：药材批次溯源扩展表（herb_batch）
--
-- 设计约定：
--   1. 不修改 inventory / herb_material / herb_origin / supplier 等现有表；
--   2. 全部采用“逻辑外键”，不建立任何物理 FOREIGN KEY 约束；
--   3. 一个批次由 (material_id, batch_no) 唯一确定，与 inventory 的唯一键保持一致；
--   4. 本表只保存库存表没有的溯源信息（产地、供应商、批次状态、备注），
--      库存数量、入库日期、有效期等仍以 inventory 为准；
--   5. 本脚本依赖 sql/herb.sql 与 sql/business.sql 的种子数据，请先执行；
--   6. 可重复执行：建表使用 IF NOT EXISTS，种子数据使用 ON DUPLICATE KEY UPDATE。
--
-- 表间逻辑关联（无物理外键）：
--   herb_batch.material_id -> herb_material.id
--   herb_batch.origin_id   -> herb_origin.id
--   herb_batch.supplier_id -> supplier.id
-- ============================================================
use herb;

-- ============================================================
-- 批次溯源扩展表
-- ============================================================
create table if not exists herb_batch(
    id int auto_increment primary key comment "主键id",
    material_id int not null comment "药材id（逻辑外键->herb_material.id）",
    batch_no varchar(50) not null comment "批次号",
    origin_id int null comment "本批产地id（逻辑外键->herb_origin.id；NULL=未登记）",
    supplier_id int null comment "本批供应商id（逻辑外键->supplier.id；NULL=未登记）",
    batch_status int not null default 0 comment "批次状态（0=在库,1=已出库,2=已封存,3=已售罄）",
    remarks varchar(200) null comment "备注",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_herb_batch_material_batch (material_id, batch_no),
    key idx_herb_batch_origin (origin_id),
    key idx_herb_batch_supplier (supplier_id),
    key idx_herb_batch_status (batch_status)
) comment "药材批次溯源扩展表（逻辑外键，无物理外键）";

-- ============================================================
-- 种子数据（对应 sql/business.sql 中 inventory 的 5 个库存批次）
--
-- 说明：
--   - 产地优先取 herb_origin_material 中该品种唯一的关联产地；
--   - 供应商取自采购明细 purchase_item -> purchase_order.supplier_id；
--   - 没有采购记录的批次 supplier_id 置 NULL，由管理端后续补录；
--   - 当前库存批次均为在库，batch_status 统一为 0。
-- ============================================================
insert into herb_batch
    (id, material_id, batch_no, origin_id, supplier_id, batch_status, remarks)
values
    (1, 1, 'BATCH_RS_202608', 1, 3, 0,
     '人参；供应商来自采购单 PO_202608003'),
    (2, 2, 'BATCH_NG_202608', 3, 1, 0,
     '三七；供应商来自采购单 PO_202608001'),
    (3, 3, 'BATCH_GJ_202608', null, 2, 0,
     '枸杞子；暂无品种-产地关联，产地待补录'),
    (4, 5, 'BATCH_CX_202608', 4, 1, 0,
     '川芎；供应商来自采购单 PO_202608001'),
    (5, 4, 'BATCH_JY_202608', 2, null, 0,
     '金银花；无采购明细，供应商待补录')
on duplicate key update
    origin_id = values(origin_id),
    supplier_id = values(supplier_id),
    batch_status = values(batch_status),
    remarks = values(remarks),
    update_time = now();

-- ============================================================
-- 可选校验：查看批次与库存、产地、供应商的对应关系
-- ============================================================
-- select
--     hb.batch_no,
--     m.material_name,
--     o.origin_name,
--     s.supplier_name,
--     hb.batch_status,
--     i.in_date,
--     i.quantity,
--     i.available_quantity
-- from herb_batch hb
-- join herb_material m on m.id = hb.material_id
-- left join herb_origin o on o.id = hb.origin_id
-- left join supplier s on s.id = hb.supplier_id
-- left join inventory i
--     on i.material_id = hb.material_id and i.batch_no = hb.batch_no
-- order by hb.id;
