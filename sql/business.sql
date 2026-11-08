-- ============================================================
-- herb 数据库：中药材业务主干表（库存/采购/销售/质检/供应商/客户/药材基础信息）
--
-- 设计约定：
--   1. 全部采用"逻辑外键"（由应用程序层维护表间关系），不使用数据库 FOREIGN KEY 约束；
--   2. 表名与字段名与后端 Sea-ORM 实体模型完全一致；
--   3. create_time / update_time 为公共字段，默认 now()；
--   4. 字符集沿用数据库默认（MySQL 8.0 默认 utf8mb4）；
--   5. 执行方式：mysql -h127.0.0.1 -uroot -p herb < sql/business.sql
--
-- 表间逻辑关联说明（无任何物理外键）：
--   - herb_base.material_code -> herb_material.material_code（一对一扩展）
--   - purchase_order.supplier_id -> supplier.id
--   - purchase_item.order_id -> purchase_order.id
--   - purchase_item.material_id -> herb_material.id
--   - sale_order.customer_id -> customer.id
--   - sale_item.order_id -> sale_order.id
--   - sale_item.material_id -> herb_material.id
--   - inventory.material_id -> herb_material.id
--   - quality_inspection.material_id -> herb_material.id
-- ============================================================
use herb;

-- ============================================================
-- 药材基本信息扩展表（中医特色字段，与 herb_material 一对一）
-- ============================================================
drop table if exists herb_base;
create table herb_base(
    id int auto_increment primary key comment "主键id（自增）",
    material_code varchar(30) unique not null comment "药材编码（唯一，关联 herb_material.material_code）",
    latin_name varchar(100) comment "拉丁学名",
    source_part varchar(50) comment "药用部位（根、茎、叶、花、果实、种子等）",
    xing varchar(20) comment "性（寒/热/温/凉/平）",
    wei varchar(20) comment "味（酸/苦/甘/辛/咸/淡）",
    meridian varchar(100) comment "归经（如 入肺经、入脾经，逗号分隔）",
    efficacy text comment "功效（如 补气养血、活血化瘀、清热解毒）",
    indication text comment "主治（适用症状）",
    usage_dosage varchar(200) comment "用法与用量",
    contraindication text comment "禁忌（如 孕妇忌用、与某药同用禁忌）",
    image_url varchar(500) comment "药材图片 URL",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间"
)comment "药材基本信息扩展表（中医特色字段）";

-- ============================================================
-- 供应商表（采购上游档案）
-- ============================================================
drop table if exists supplier;
create table supplier(
    id int auto_increment primary key comment "主键id（自增）",
    supplier_code varchar(30) unique not null comment "供应商编码（唯一）",
    supplier_name varchar(100) not null comment "供应商名称",
    contact_person varchar(50) comment "联系人",
    phone varchar(20) comment "联系电话",
    address varchar(200) comment "地址",
    qualification varchar(100) comment "资质证书（GAP/有机认证等）",
    level int default 0 comment "供应商等级（0=普通,1=重点,2=战略）",
    credit_score int default 100 comment "信用评分",
    status int default 0 comment "状态（0=启用,1=停用）",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间"
)comment "供应商表";

-- ============================================================
-- 客户表（销售下游档案）
-- ============================================================
drop table if exists customer;
create table customer(
    id int auto_increment primary key comment "主键id（自增）",
    customer_code varchar(30) unique not null comment "客户编码（唯一）",
    customer_name varchar(100) not null comment "客户名称",
    contact_person varchar(50) comment "联系人",
    phone varchar(20) comment "联系电话",
    address varchar(200) comment "地址",
    level int default 0 comment "客户等级（0=普通,1=VIP,2=合作）",
    credit_limit decimal(12,2) default 0 comment "信用额度",
    status int default 0 comment "状态（0=启用,1=停用）",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间"
)comment "客户表";

-- ============================================================
-- 采购订单表（入库单头）
-- ============================================================
drop table if exists purchase_order;
create table purchase_order(
    id int auto_increment primary key comment "主键id（自增）",
    order_code varchar(30) unique not null comment "采购单号（唯一）",
    supplier_id int not null comment "逻辑外键->supplier.id",
    purchase_date datetime not null comment "采购日期",
    total_amount decimal(12,2) not null default 0 comment "订单总金额",
    status int default 0 comment "订单状态（0=待审核,1=已审核,2=已入库,3=已取消）",
    handler varchar(50) comment "经手人",
    remarks varchar(200) comment "备注",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    key idx_supplier_id (supplier_id),
    key idx_status (status)
)comment "采购订单表";

-- ============================================================
-- 采购明细表（入库单行）
-- ============================================================
drop table if exists purchase_item;
create table purchase_item(
    id int auto_increment primary key comment "主键id（自增）",
    order_id int not null comment "逻辑外键->purchase_order.id",
    material_id int not null comment "逻辑外键->herb_material.id",
    quantity decimal(12,3) not null comment "采购数量",
    unit varchar(20) not null comment "单位（kg/g/袋/箱等）",
    unit_price decimal(12,4) not null comment "单价",
    total_price decimal(12,4) not null comment "小计金额",
    batch_no varchar(50) comment "批次号",
    production_date date comment "生产日期",
    expiry_date date comment "有效期至",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    key idx_order_id (order_id),
    key idx_material_id (material_id),
    key idx_batch_no (batch_no)
)comment "采购明细表";

-- ============================================================
-- 销售订单表（出库单头）
-- ============================================================
drop table if exists sale_order;
create table sale_order(
    id int auto_increment primary key comment "主键id（自增）",
    order_code varchar(30) unique not null comment "销售单号（唯一）",
    customer_id int not null comment "逻辑外键->customer.id",
    sale_date datetime not null comment "销售日期",
    total_amount decimal(12,2) not null default 0 comment "订单总金额",
    status int default 0 comment "订单状态（0=待出库,1=已出库,2=已取消）",
    handler varchar(50) comment "经手人",
    remarks varchar(200) comment "备注",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    key idx_customer_id (customer_id),
    key idx_status (status)
)comment "销售订单表";

-- ============================================================
-- 销售明细表（出库单行）
-- ============================================================
drop table if exists sale_item;
create table sale_item(
    id int auto_increment primary key comment "主键id（自增）",
    order_id int not null comment "逻辑外键->sale_order.id",
    material_id int not null comment "逻辑外键->herb_material.id",
    quantity decimal(12,3) not null comment "销售数量",
    unit varchar(20) not null comment "单位",
    unit_price decimal(12,4) not null comment "单价",
    total_price decimal(12,4) not null comment "小计金额",
    batch_no varchar(50) comment "出库批次号",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    key idx_order_id (order_id),
    key idx_material_id (material_id),
    key idx_batch_no (batch_no)
)comment "销售明细表";

-- ============================================================
-- 库存表（支持批次管理、有效期）
-- ============================================================
drop table if exists inventory;
create table inventory(
    id int auto_increment primary key comment "主键id（自增）",
    material_id int not null comment "逻辑外键->herb_material.id",
    batch_no varchar(50) not null comment "批次号",
    quantity decimal(12,3) not null default 0 comment "当前库存数量",
    available_quantity decimal(12,3) not null default 0 comment "可用数量",
    unit varchar(20) not null comment "单位",
    unit_price decimal(12,4) default 0 comment "单价",
    in_date datetime comment "入库日期",
    expiry_date date comment "有效期至",
    location varchar(100) comment "库位",
    status int default 0 comment "库存状态（0=正常,1=预警,2=缺货）",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    unique key uk_material_batch (material_id, batch_no),
    key idx_material_id (material_id),
    key idx_batch_no (batch_no),
    key idx_status (status)
)comment "库存表";

-- ============================================================
-- 质量检验表（农残/重金属/硫磺/有效成分等）
-- ============================================================
drop table if exists quality_inspection;
create table quality_inspection(
    id int auto_increment primary key comment "主键id（自增）",
    inspection_code varchar(30) unique not null comment "检验单号（唯一）",
    material_id int not null comment "逻辑外键->herb_material.id",
    batch_no varchar(50) not null comment "检验批次号",
    inspection_item varchar(100) not null comment "检验项目（如 农残、重金属、硫磺含量）",
    result varchar(200) comment "检验结果",
    qualified int default 0 comment "是否合格（0=不合格,1=合格）",
    inspector varchar(50) comment "检验人",
    inspection_date datetime comment "检验日期",
    certificate_no varchar(100) comment "检验证书编号",
    create_time datetime default now() comment "创建时间",
    update_time datetime default now() comment "更新时间",
    key idx_material_id (material_id),
    key idx_batch_no (batch_no),
    key idx_qualified (qualified)
)comment "质量检验表";

-- ============================================================
-- 种子数据（示例数据，用于开发联调与接口演示）
-- ============================================================

-- 药材基本信息扩展（对应 herb_material 种子数据的 5 条品种）
insert into herb_base(id, material_code, latin_name, source_part, xing, wei, meridian, efficacy, indication, usage_dosage, contraindication, image_url) values
(1, 'MAT_GINSENG', 'Panax ginseng', '根及根茎', '温', '甘、微苦', '肺、脾经', '大补元气，复脉固脱，补脾肺，生津，安神', '元气虚脱证，脏虚劳伤，神倦体困，食少胃虚，肺虚咳喘，内消渴，心虚怔忡，失血后气虚，口干伤津，内热消渴，小便不利', '每日剂量3~9克，入煎剂，或入丸、散剂；入细末1.5~3克', '实热未除证、外感实证、高血压患者忌用', 'https://example.com/images/ginseng.jpg'),
(2, 'MAT_NOTOGINSENG', 'Panax notoginseng', '根及根茎', '温', '甘、微苦', '肝、胃经', '散瘀止血，定痛，化瘀', '瘀血出血证，瘀血胸腹疼痛，跌仆损伤，吐血、衄血、便血、尿血，外伤出血，痈肿疼痛', '每日剂量3~10克，入丸、散剂或入煎剂；外用适量，研末调敷', '孕妇慎用', 'https://example.com/images/notoginseng.jpg'),
(3, 'MAT_GOJI', 'Lycium barbarum', '成熟果实', '平', '甘', '肝、肾经', '滋补肝肾，益精明目', '肝肾不足证，腰膝酸痛，头晕目眩，内热消渴，血虚萎黄，肝肾阴虚所致的目赤不明、夜盲、视力减退；外用治风火赤眼', '每次6~12克，入煎剂；或入丸、散剂', '脾虚有湿、泄泻者慎用', 'https://example.com/images/goji.jpg'),
(4, 'MAT_HONEYSUCKLE', 'Lonicera japonica', '花蕾或初开的花', '寒', '甘', '肺、心、胃经', '清热解毒，疏风散热', '痈肿疔疮，痰热咳嗽，中暑热病，温病初期，热毒血痢，痈肿初起，痧疹初起，痈疽疔疮，肺痈，肠痈，乳痈，痄腮，痈疖', '每日剂量15~30克，入煎剂', '体虚寒者慎用', 'https://example.com/images/honeysuckle.jpg'),
(5, 'MAT_CHUANXIONG', 'Ligusticum chuanxiong', '根茎', '温', '辛', '肝、胆经', '活血行气，祛风止痛', '气滞血瘀证，头痛（尤宜于风湿头痛、血瘀头痛、气滞头痛），胁肋疼痛，胃痛，心痛，痛经，脱疽肛肿，跌打损伤', '每日剂量3~9克，入煎剂，或入丸、散剂；入细末每次1~2克，吞服', '阴虚血燥、经血崩漏、孕妇忌用', 'https://example.com/images/chuanxiong.jpg');

-- 供应商（5 条）
insert into supplier(id, supplier_code, supplier_name, contact_person, phone, address, qualification, level, credit_score, status) values
(1, 'SUP_001', '云南云药生物科技有限公司', '李经理', '13800000010', '云南省昆明市呈贡区', 'GAP认证基地', 2, 95, 0),
(2, 'SUP_002', '河南怀药贸易有限公司', '王总监', '13800000011', '河南省焦作市博爱县', '道地药材认证', 1, 90, 0),
(3, 'SUP_003', '四川川药种植合作社', '张负责人', '13800000012', '四川省成都市温江区', '有机认证', 1, 88, 0),
(4, 'SUP_004', '安徽亳州药材市场', '赵老板', '13800000013', '安徽省亳州市谯城区', '集散地商户', 0, 85, 0),
(5, 'SUP_005', '吉林长白山药业', '孙主管', '13800000014', '吉林省延边州', 'GAP认证基地', 2, 92, 0);

-- 客户（5 条）
insert into customer(id, customer_code, customer_name, contact_person, phone, address, level, credit_limit, status) values
(1, 'CUS_001', '北京同仁堂药店', '陈店长', '13800000020', '北京市东城区前门大街', 2, 50000.00, 0),
(2, 'CUS_002', '上海老号中药房', '吴主管', '13800000021', '上海市黄浦区南京东路', 1, 30000.00, 0),
(3, 'CUS_003', '广州白云山医药', '陈采购', '13800000022', '广州市白云区机场路', 2, 80000.00, 0),
(4, 'CUS_004', '成都同济堂', '周店长', '13800000023', '成都市武侯区人民南路', 0, 15000.00, 0),
(5, 'CUS_005', '个人中药爱好者', '王先生', '13800000024', '深圳市南山区', 0, 5000.00, 0);

-- 采购订单（3 条）
insert into purchase_order(id, order_code, supplier_id, purchase_date, total_amount, status, handler, remarks) values
(1, 'PO_202608001', 1, '2026-08-05 09:00:00', 12500.00, 2, '张伟', '三七批量采购，云南主产区直供'),
(2, 'PO_202608002', 2, '2026-08-10 10:30:00', 8600.00, 2, '李悦', '枸杞子采购，河南怀药'),
(3, 'PO_202608003', 3, '2026-08-15 14:00:00', 15200.00, 1, '王芳', '川芎待审核，四川川药');

-- 采购明细（5 条）
insert into purchase_item(id, order_id, material_id, quantity, unit, unit_price, total_price, batch_no, production_date, expiry_date) values
(1, 1, 2, 50.000, 'kg', 200.0000, 10000.0000, 'BATCH_NG_202608', '2026-06-01', '2028-05-31'),
(2, 1, 5, 25.000, 'kg', 100.0000, 2500.0000, 'BATCH_CX_202608', '2026-05-15', '2028-04-30'),
(3, 2, 3, 100.000, 'kg', 86.0000, 8600.0000, 'BATCH_GJ_202608', '2026-07-01', '2028-06-30'),
(4, 3, 5, 100.000, 'kg', 152.0000, 15200.0000, 'BATCH_CX_202608B', '2026-07-15', '2028-07-14'),
(5, 3, 1, 50.000, 'kg', 300.0000, 15000.0000, 'BATCH_RS_202608', '2026-08-01', '2028-07-31');

-- 销售订单（3 条）
insert into sale_order(id, order_code, customer_id, sale_date, total_amount, status, handler, remarks) values
(1, 'SO_202608001', 1, '2026-08-20 11:00:00', 15000.00, 1, '张伟', '北京同仁堂批量采购，三七'),
(2, 'SO_202608002', 2, '2026-08-22 15:30:00', 4300.00, 1, '李悦', '上海老号，枸杞子'),
(3, 'SO_202608003', 3, '2026-08-25 09:30:00', 22800.00, 0, '王芳', '广州白云山，待出库');

-- 销售明细（4 条）
insert into sale_item(id, order_id, material_id, quantity, unit, unit_price, total_price, batch_no) values
(1, 1, 2, 30.000, 'kg', 500.0000, 15000.0000, 'BATCH_NG_202608'),
(2, 2, 3, 50.000, 'kg', 86.0000, 4300.0000, 'BATCH_GJ_202608'),
(3, 3, 1, 40.000, 'kg', 400.0000, 16000.0000, 'BATCH_RS_202608'),
(4, 3, 5, 30.000, 'kg', 226.6667, 6800.0000, 'BATCH_CX_202608B');

-- 库存（5 条，含不同批次）
insert into inventory(id, material_id, batch_no, quantity, available_quantity, unit, unit_price, in_date, expiry_date, location, status) values
(1, 1, 'BATCH_RS_202608', 50.000, 10.000, 'kg', 300.0000, '2026-08-01 08:00:00', '2028-07-31', 'A-01-01', 0),
(2, 2, 'BATCH_NG_202608', 50.000, 20.000, 'kg', 200.0000, '2026-08-05 09:00:00', '2028-05-31', 'A-01-02', 0),
(3, 3, 'BATCH_GJ_202608', 100.000, 50.000, 'kg', 86.0000, '2026-08-10 10:30:00', '2028-06-30', 'A-02-01', 0),
(4, 5, 'BATCH_CX_202608', 100.000, 70.000, 'kg', 152.0000, '2026-08-15 14:00:00', '2028-07-14', 'A-02-02', 0),
(5, 4, 'BATCH_JY_202608', 80.000, 80.000, 'kg', 120.0000, '2026-08-10 11:00:00', '2028-08-09', 'A-03-01', 0);

-- 质量检验（5 条）
insert into quality_inspection(id, inspection_code, material_id, batch_no, inspection_item, result, qualified, inspector, inspection_date, certificate_no) values
(1, 'QC_202608001', 1, 'BATCH_RS_202608', '农残', '未检出超标农药残留', 1, '陈明', '2026-08-06 10:00:00', 'QC-2026-001'),
(2, 'QC_202608002', 2, 'BATCH_NG_202608', '重金属（铅、汞、砷、镉）', '各重金属含量均在限量内', 1, '陈明', '2026-08-06 11:00:00', 'QC-2026-002'),
(3, 'QC_202608003', 3, 'BATCH_GJ_202608', '硫磺含量', '未检出硫磺熏硫', 1, '陈明', '2026-08-11 09:00:00', 'QC-2026-003'),
(4, 'QC_202608004', 5, 'BATCH_CX_202608', '有效成分（川芎嗪）', '含量符合药典标准', 1, '陈明', '2026-08-16 14:00:00', 'QC-2026-004'),
(5, 'QC_202608005', 4, 'BATCH_JY_202608', '微生物限度', '菌落总数符合标准', 1, '陈明', '2026-08-11 16:00:00', 'QC-2026-005');
