-- Active: 1789960560307@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：处方调剂表（处方主表 + 处方明细表）
--
-- 设计约定：
--   1. 全部采用“逻辑外键”，不建立任何物理 FOREIGN KEY 约束；
--   2. 处方明细通过 prescription_id 逻辑关联处方主表；
--   3. 金额由后端按明细计算：amount = dosage * unit_price，
--      total_amount = sum(prescription_item.amount)；
--   4. status 状态：0=待调剂, 1=调剂中, 2=已完成, 3=已取消；
--   5. 本脚本依赖 sql/herb.sql 的药材种子数据（id = 1..5），请先执行；
--   6. 可重复执行：建表使用 IF NOT EXISTS，种子数据使用 ON DUPLICATE KEY UPDATE。
--
-- 表间逻辑关联（无物理外键）：
--   prescription_item.prescription_id -> prescription.id
--   prescription_item.material_id     -> herb_material.id
-- ============================================================
use herb;

-- ============================================================
-- 处方主表
-- ============================================================
create table if not exists prescription(
    id int auto_increment primary key comment "主键id",
    prescription_code varchar(30) not null comment "处方编号（唯一）",
    patient_name varchar(50) not null comment "患者姓名",
    patient_phone varchar(20) null comment "患者电话",
    doctor_name varchar(50) null comment "开方医生",
    pharmacist_name varchar(50) null comment "调剂药师（NULL=待分配）",
    status int not null default 0 comment "状态（0=待调剂,1=调剂中,2=已完成,3=已取消）",
    total_amount decimal(12,2) not null default 0 comment "处方金额（明细汇总）",
    prescribed_at datetime not null comment "开方时间",
    completed_at datetime null comment "完成时间",
    remarks varchar(200) null comment "备注",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_prescription_code (prescription_code),
    key idx_prescription_status (status),
    key idx_prescription_prescribed_at (prescribed_at)
) comment "处方主表（逻辑外键，无物理外键）";

-- ============================================================
-- 处方明细表
-- ============================================================
create table if not exists prescription_item(
    id int auto_increment primary key comment "主键id",
    prescription_id int not null comment "处方id（逻辑外键->prescription.id）",
    material_id int not null comment "药材id（逻辑外键->herb_material.id）",
    dosage decimal(12,3) not null comment "剂量",
    unit varchar(20) not null default 'g' comment "单位",
    unit_price decimal(12,4) not null default 0 comment "单价",
    amount decimal(12,2) not null default 0 comment "小计金额（剂量×单价）",
    usage_text varchar(200) null comment "用法（先煎/后下/另煎等）",
    create_time datetime not null default now() comment "创建时间",
    update_time datetime not null default now() on update now() comment "更新时间",
    unique key uk_prescription_material (prescription_id, material_id),
    key idx_prescription_item_material (material_id)
) comment "处方明细表（逻辑外键，无物理外键）";

-- ============================================================
-- 种子数据：8 张处方（待调剂 2、调剂中 2、已完成 3、已取消 1）
-- 药材 id 对应 sql/herb.sql：
--   1=人参, 2=三七, 3=枸杞子, 4=金银花, 5=川芎
-- ============================================================
insert into prescription
    (id, prescription_code, patient_name, patient_phone, doctor_name,
     pharmacist_name, status, total_amount, prescribed_at, completed_at, remarks)
values
    (1, 'RX20261012001', '王建国', '13800001001', '李明远',
     null, 0, 186.50, '2026-10-12 09:20:00', null, '示例处方：待调剂'),
    (2, 'RX20261012002', '刘秀英', '13800001002', '李明远',
     '张桂芳', 1, 132.00, '2026-10-12 09:45:00', null, '示例处方：调剂中'),
    (3, 'RX20261011018', '陈志强', '13800001003', '赵慧敏',
     '张桂芳', 2, 224.80, '2026-10-11 15:02:00', '2026-10-11 16:10:00', '示例处方：已完成'),
    (4, 'RX20261011012', '周晓琳', '13800001004', '赵慧敏',
     '李海涛', 2, 98.60, '2026-10-11 11:30:00', '2026-10-11 12:05:00', '示例处方：已完成'),
    (5, 'RX20261011005', '吴天成', '13800001005', '李明远',
     '李海涛', 3, 154.20, '2026-10-11 09:10:00', null, '示例处方：已取消'),
    (6, 'RX20261010021', '孙丽娟', '13800001006', '王海燕',
     '张桂芳', 2, 168.00, '2026-10-10 16:40:00', '2026-10-10 17:20:00', '示例处方：已完成'),
    (7, 'RX20261010009', '郑浩', '13800001007', '王海燕',
     null, 0, 120.40, '2026-10-10 10:05:00', null, '示例处方：待调剂'),
    (8, 'RX20261009016', '黄春梅', '13800001008', '赵慧敏',
     '李海涛', 1, 205.70, '2026-10-09 14:22:00', null, '示例处方：调剂中')
on duplicate key update
    patient_name = values(patient_name),
    patient_phone = values(patient_phone),
    doctor_name = values(doctor_name),
    pharmacist_name = values(pharmacist_name),
    status = values(status),
    total_amount = values(total_amount),
    prescribed_at = values(prescribed_at),
    completed_at = values(completed_at),
    remarks = values(remarks),
    update_time = now();

-- ============================================================
-- 处方明细（27 条，金额与上方 total_amount 一一对应）
-- ============================================================
insert into prescription_item
    (id, prescription_id, material_id, dosage, unit, unit_price, amount, usage_text)
values
    -- 处方 1：人参 72.00 + 枸杞子 37.50 + 川芎 27.00 + 金银花 50.00 = 186.50
    (1, 1, 1, 6.000, 'g', 12.0000, 72.00, '另煎兑服'),
    (2, 1, 3, 15.000, 'g', 2.5000, 37.50, '同煎'),
    (3, 1, 5, 9.000, 'g', 3.0000, 27.00, '同煎'),
    (4, 1, 4, 10.000, 'g', 5.0000, 50.00, '后下'),

    -- 处方 2：三七 60.00 + 枸杞子 30.00 + 川芎 42.00 = 132.00
    (5, 2, 2, 6.000, 'g', 10.0000, 60.00, '研粉冲服'),
    (6, 2, 3, 12.000, 'g', 2.5000, 30.00, '同煎'),
    (7, 2, 5, 14.000, 'g', 3.0000, 42.00, '同煎'),

    -- 处方 3：人参 96.00 + 三七 40.00 + 枸杞子 37.50 + 川芎 51.30 = 224.80
    (8, 3, 1, 8.000, 'g', 12.0000, 96.00, '另煎兑服'),
    (9, 3, 2, 4.000, 'g', 10.0000, 40.00, '研粉冲服'),
    (10, 3, 3, 15.000, 'g', 2.5000, 37.50, '同煎'),
    (11, 3, 5, 17.100, 'g', 3.0000, 51.30, '同煎'),

    -- 处方 4：枸杞子 50.00 + 金银花 30.00 + 川芎 18.60 = 98.60
    (12, 4, 3, 20.000, 'g', 2.5000, 50.00, '同煎'),
    (13, 4, 4, 6.000, 'g', 5.0000, 30.00, '后下'),
    (14, 4, 5, 6.200, 'g', 3.0000, 18.60, '同煎'),

    -- 处方 5：人参 72.00 + 三七 50.00 + 枸杞子 32.20 = 154.20
    (15, 5, 1, 6.000, 'g', 12.0000, 72.00, '另煎兑服'),
    (16, 5, 2, 5.000, 'g', 10.0000, 50.00, '研粉冲服'),
    (17, 5, 3, 12.880, 'g', 2.5000, 32.20, '同煎'),

    -- 处方 6：人参 84.00 + 枸杞子 50.00 + 金银花 34.00 = 168.00
    (18, 6, 1, 7.000, 'g', 12.0000, 84.00, '另煎兑服'),
    (19, 6, 3, 20.000, 'g', 2.5000, 50.00, '同煎'),
    (20, 6, 4, 6.800, 'g', 5.0000, 34.00, '后下'),

    -- 处方 7：三七 60.00 + 枸杞子 40.00 + 川芎 20.40 = 120.40
    (21, 7, 2, 6.000, 'g', 10.0000, 60.00, '研粉冲服'),
    (22, 7, 3, 16.000, 'g', 2.5000, 40.00, '同煎'),
    (23, 7, 5, 6.800, 'g', 3.0000, 20.40, '同煎'),

    -- 处方 8：人参 108.00 + 三七 50.00 + 金银花 35.70 + 川芎 12.00 = 205.70
    (24, 8, 1, 9.000, 'g', 12.0000, 108.00, '另煎兑服'),
    (25, 8, 2, 5.000, 'g', 10.0000, 50.00, '研粉冲服'),
    (26, 8, 4, 7.140, 'g', 5.0000, 35.70, '后下'),
    (27, 8, 5, 4.000, 'g', 3.0000, 12.00, '同煎')
on duplicate key update
    prescription_id = values(prescription_id),
    material_id = values(material_id),
    dosage = values(dosage),
    unit = values(unit),
    unit_price = values(unit_price),
    amount = values(amount),
    usage_text = values(usage_text),
    update_time = now();

-- ============================================================
-- 可选校验：处方针数与明细金额合计是否一致
-- ============================================================
-- select
--     p.prescription_code,
--     p.patient_name,
--     p.status,
--     p.total_amount,
--     sum(i.amount) as item_amount,
--     count(i.id) as item_count
-- from prescription p
-- left join prescription_item i on i.prescription_id = p.id
-- group by p.id, p.prescription_code, p.patient_name, p.status, p.total_amount
-- order by p.id;
