-- ============================================================
-- herb 数据库：药材产地表 / 药材分类表 建表脚本
--
-- 设计约定：
--   1. 全部采用"逻辑外键"（由应用程序层维护表间关系），
--      不使用数据库 FOREIGN KEY 约束——避免物理外键带来的
--      写入校验开销、行级加锁、DDL 变更与数据迁移负担；
--   2. 表名与字段名与后端 ORM 模型完全一致（应用层建表时自动对齐）：
--        herb/origin/model.py   -> HerbOrigin   -> herb_origin
--        herb/category/model.py -> HerbCategory -> herb_category
--      create_time / update_time 为 models/bas.py Base 公共字段约定；
--   3. 字符集沿用数据库默认（MySQL 8.0 默认 utf8mb4）；
--   4. 执行方式：mysql -h127.0.0.1 -uroot -p herb < sql/herb.sql
--
-- 表间逻辑关联说明（无任何物理外键）：
--   - herb_category.parent_id 是"自关联逻辑外键"：指向本表 id
--     （0 = 顶级分类），由应用层在写入时校验父分类存在性与层级深度；
--   - herb_origin 独立于 herb_category，两者与"药材"业务对象的关联
--     均由应用层通过在业务代码中维护（后续如新增药材表再行扩展）；
--   - 唯一约束（origin_code / category_code）与普通索引（parent_id）
--     是应用层定位与树形查询的依据，同样不在库内声明外键。
-- ============================================================
use herb;

-- ============================================================
-- 药材产地表
-- 表间关系：独立实体表；与药材的关联由应用层逻辑维护（无物理外键）
-- ============================================================
drop table if exists herb_origin;
create table herb_origin(
    id int auto_increment primary key comment "主键id（自增）",
    origin_code varchar(30) unique not null comment "产区编码（唯一，接口定位标识）",
    origin_name varchar(50) not null comment "产区名称",
    province varchar(50) comment "所属省份（可空）",
    location varchar(200) comment "地理位置（可空）",
    climate varchar(200) comment "气候特征（可空）",
    soil varchar(200) comment "土壤条件（可空）",
    description varchar(200) comment "产区描述（可空）",
    create_time datetime default now() comment "创建时间（Base 公共字段）",
    update_time datetime default now() comment "更新时间（Base 公共字段）"
)comment "药材产地表";

-- ============================================================
-- 药材分类表（树形结构，支持多级分类）
-- 表间关系：
--   parent_id 为自关联逻辑外键 -> 本表 id（0=顶级），
--   由应用层校验父分类存在性，数据库不建立 FOREIGN KEY 约束
-- ============================================================
drop table if exists herb_category;
create table herb_category(
    id int auto_increment primary key comment "主键id（自增）",
    category_code varchar(30) unique not null comment "分类编码（唯一，接口定位标识）",
    category_name varchar(50) not null comment "分类名称",
    parent_id int default 0 comment "父分类id（逻辑外键->本表id，0=顶级；由应用层校验存在性）",
    sort int default 0 comment "排序号（同级分类升序展示）",
    status int default 0 comment "状态（0=启用，1=停用）",
    description varchar(200) comment "分类描述（可空）",
    create_time datetime default now() comment "创建时间（Base 公共字段）",
    update_time datetime default now() comment "更新时间（Base 公共字段）",
    -- 树形遍历（按父分类查子分类）的应用层查询索引；外键关系仍由应用层维护
    key idx_parent_id (parent_id)
)comment "药材分类表";

-- ============================================================
-- 种子数据（示例数据，用于开发联调与接口演示）
-- 说明：
--   - status 统一取默认 0（启用）；create_time/update_time 由数据库默认 now() 填充；
--   - herb_category.parent_id 为逻辑外键（指向本表 id，应用层维护），
--     示例数据构成两级树形结构：
--       1 根茎类 ─┬─ 5 人参
--                └─ 6 三七
--       2 果实种子类 ─ 7 枸杞子
--       3 花类 ─ 8 金银花
--       4 动物类（顶级，暂无子分类）
-- ============================================================

-- 药材产地：5 条道地药材代表产区
insert into herb_origin(id, origin_code, origin_name, province, description) values
(1, 'ORI_JL', '吉林长白山产区', '吉林', '人参、五味子等道地药材核心产区'),
(2, 'ORI_HN', '河南怀药产区', '河南', '怀地黄、怀山药、怀牛膝、怀菊花（四大怀药）产地'),
(3, 'ORI_YN', '云南云药产区', '云南', '三七、茯苓、滇重楼等云药主产区'),
(4, 'ORI_SC', '四川川药产区', '四川', '川芎、川贝母、附子等川药主产区'),
(5, 'ORI_AH', '安徽亳州产区', '安徽', '全国最大中药材集散地，亳白芍、亳菊原产地');

-- 药材分类：两级树形结构（parent_id 逻辑外键演示，0=顶级）
insert into herb_category(id, category_code, category_name, parent_id, sort) values
(1, 'CAT_GEN', '根茎类', 0, 1),
(2, 'CAT_FRUIT', '果实种子类', 0, 2),
(3, 'CAT_FLOWER', '花类', 0, 3),
(4, 'CAT_ANIMAL', '动物类', 0, 4),
(5, 'CAT_GEN_GINSENG', '人参', 1, 1),
(6, 'CAT_GEN_NOTOGINSENG', '三七', 1, 2),
(7, 'CAT_FRUIT_GOJI', '枸杞子', 2, 1),
(8, 'CAT_FLOWER_HONEYSUCKLE', '金银花', 3, 1);

-- ============================================================
-- 药材品种表
-- 表间关系：category_id 逻辑指向 herb_category.id（0=未归类），
--           由应用层校验分类存在性，不建立 FOREIGN KEY 约束
-- ============================================================
drop table if exists herb_material;
create table herb_material(
    id int auto_increment primary key comment "主键id（自增）",
    material_code varchar(30) unique not null comment "品种编码（唯一，接口定位标识）",
    material_name varchar(50) not null comment "品种名称",
    category_id int not null default 0 comment "逻辑外键->herb_category.id（0=未归类；由应用层校验存在性）",
    description varchar(200) comment "品种描述（可空）",
    status int not null default 0 comment "状态（0=启用，1=停用）",
    create_time datetime default now() comment "创建时间（Base 公共字段）",
    update_time datetime default now() comment "更新时间（Base 公共字段）",
    -- 按分类查品种的应用层查询索引；外键关系仍由应用层维护
    key idx_category_id (category_id)
)comment "药材品种表";

-- ============================================================
-- 药材产地-品种关联表（多对多，逻辑外键，无物理 FOREIGN KEY）
-- ============================================================
drop table if exists herb_origin_material;
create table herb_origin_material(
    id int auto_increment primary key comment "主键id（自增）",
    origin_id int not null comment "逻辑外键->herb_origin.id",
    material_id int not null comment "逻辑外键->herb_material.id",
    create_time datetime default now() comment "创建时间（Base 公共字段）",
    update_time datetime default now() comment "更新时间（Base 公共字段）",
    -- 联合唯一：同一产地与同一品种只允许关联一次
    unique key uk_origin_material (origin_id, material_id),
    -- 按品种反查关联产地的应用层查询索引
    key idx_material_id (material_id)
)comment "药材产地-品种关联表";

-- ============================================================
-- 品种与关联种子数据（示例数据，用于开发联调与接口演示）
-- 品种：5 条（category_id 逻辑指向上方 herb_category 种子）
-- 关联：4 条（origin_id 逻辑指向上方 herb_origin 种子：1吉林 2河南 3云南 4四川 5安徽）
-- ============================================================
insert into herb_material(id, material_code, material_name, category_id, description, status) values
(1, 'MAT_GINSENG', '人参', 5, '五加科人参属，大补元气', 0),
(2, 'MAT_NOTOGINSENG', '三七', 6, '五加科人参属三七，散瘀止血', 0),
(3, 'MAT_GOJI', '枸杞子', 7, '茄科枸杞，滋补肝肾', 0),
(4, 'MAT_HONEYSUCKLE', '金银花', 8, '忍冬科，清热解毒', 0),
(5, 'MAT_CHUANXIONG', '川芎', 1, '伞形科川芎，活血行气', 0);

insert into herb_origin_material(origin_id, material_id) values
(1, 1), -- 人参 -> 吉林长白山产区
(3, 2), -- 三七 -> 云南云药产区
(4, 5), -- 川芎 -> 四川川药产区
(2, 4); -- 金银花 -> 河南怀药产区