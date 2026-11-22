-- MySQL dump 10.13  Distrib 8.0.27, for Win64 (x86_64)
--
-- Host: 127.0.0.1    Database: herb
-- ------------------------------------------------------
-- Server version	8.0.27

/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!50503 SET NAMES utf8mb4 */;
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40103 SET TIME_ZONE='+00:00' */;
/*!40014 SET @OLD_UNIQUE_CHECKS=@@UNIQUE_CHECKS, UNIQUE_CHECKS=0 */;
/*!40014 SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0 */;
/*!40101 SET @OLD_SQL_MODE=@@SQL_MODE, SQL_MODE='NO_AUTO_VALUE_ON_ZERO' */;
/*!40111 SET @OLD_SQL_NOTES=@@SQL_NOTES, SQL_NOTES=0 */;

--
-- Current Database: `herb`
--

CREATE DATABASE /*!32312 IF NOT EXISTS*/ `herb` /*!40100 DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci */ /*!80016 DEFAULT ENCRYPTION='N' */;

USE `herb`;

--
-- Table structure for table `customer`
--

DROP TABLE IF EXISTS `customer`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `customer` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `customer_code` varchar(30) NOT NULL COMMENT '客户编码（唯一）',
  `customer_name` varchar(100) NOT NULL COMMENT '客户名称',
  `contact_person` varchar(50) DEFAULT NULL COMMENT '联系人',
  `phone` varchar(20) DEFAULT NULL COMMENT '联系电话',
  `address` varchar(200) DEFAULT NULL COMMENT '地址',
  `level` int DEFAULT '0' COMMENT '客户等级（0=普通,1=VIP,2=合作）',
  `credit_limit` decimal(12,2) DEFAULT '0.00' COMMENT '信用额度',
  `status` int DEFAULT '0' COMMENT '状态（0=启用,1=停用）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `customer_code` (`customer_code`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='客户表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `customer`
--

LOCK TABLES `customer` WRITE;
/*!40000 ALTER TABLE `customer` DISABLE KEYS */;
INSERT INTO `customer` VALUES (1,'CUS_001','北京同仁堂药店','陈店长','13800000020','北京市东城区前门大街',2,50000.00,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'CUS_002','上海老号中药房','吴主管','13800000021','上海市黄浦区南京东路',1,30000.00,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'CUS_003','广州白云山医药','陈采购','13800000022','广州市白云区机场路',2,80000.00,0,'2026-11-08 18:10:41','2026-11-22 03:11:30'),(4,'CUS_004','成都同济堂','周店长','13800000023','成都市武侯区人民南路',0,15000.00,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(5,'CUS_005','个人中药爱好者','王先生','13800000024','深圳市南山区',0,5000.00,0,'2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `customer` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_base`
--

DROP TABLE IF EXISTS `herb_base`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_base` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `material_code` varchar(30) NOT NULL COMMENT '药材编码（唯一，关联 herb_material.material_code）',
  `latin_name` varchar(100) DEFAULT NULL COMMENT '拉丁学名',
  `source_part` varchar(50) DEFAULT NULL COMMENT '药用部位（根、茎、叶、花、果实、种子等）',
  `xing` varchar(20) DEFAULT NULL COMMENT '性（寒/热/温/凉/平）',
  `wei` varchar(20) DEFAULT NULL COMMENT '味（酸/苦/甘/辛/咸/淡）',
  `meridian` varchar(100) DEFAULT NULL COMMENT '归经（如 入肺经、入脾经，逗号分隔）',
  `efficacy` text COMMENT '功效（如 补气养血、活血化瘀、清热解毒）',
  `indication` text COMMENT '主治（适用症状）',
  `usage_dosage` varchar(200) DEFAULT NULL COMMENT '用法与用量',
  `contraindication` text COMMENT '禁忌（如 孕妇忌用、与某药同用禁忌）',
  `image_url` varchar(500) DEFAULT NULL COMMENT '药材图片 URL',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `material_code` (`material_code`)
) ENGINE=InnoDB AUTO_INCREMENT=7 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材基本信息扩展表（中医特色字段）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_base`
--

LOCK TABLES `herb_base` WRITE;
/*!40000 ALTER TABLE `herb_base` DISABLE KEYS */;
INSERT INTO `herb_base` VALUES (1,'MAT_GINSENG','Panax ginseng','根及根茎','温','甘、微苦','肺、脾经','大补元气，复脉固脱，补脾肺，生津，安神','元气虚脱证，脏虚劳伤，神倦体困，食少胃虚，肺虚咳喘，内消渴，心虚怔忡，失血后气虚，口干伤津，内热消渴，小便不利','每日剂量3~9克，入煎剂，或入丸、散剂；入细末1.5~3克','实热未除证、外感实证、高血压患者忌用','https://example.com/images/ginseng.jpg','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'MAT_NOTOGINSENG','Panax notoginseng','根及根茎','温','甘、微苦','肝、胃经','散瘀止血，定痛，化瘀','瘀血出血证，瘀血胸腹疼痛，跌仆损伤，吐血、衄血、便血、尿血，外伤出血，痈肿疼痛','每日剂量3~10克，入丸、散剂或入煎剂；外用适量，研末调敷','孕妇慎用','https://example.com/images/notoginseng.jpg','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'MAT_GOJI','Lycium barbarum','成熟果实','平','甘','肝、肾经','滋补肝肾，益精明目','肝肾不足证，腰膝酸痛，头晕目眩，内热消渴，血虚萎黄，肝肾阴虚所致的目赤不明、夜盲、视力减退；外用治风火赤眼','每次6~12克，入煎剂；或入丸、散剂','脾虚有湿、泄泻者慎用','https://example.com/images/goji.jpg','2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,'MAT_HONEYSUCKLE','Lonicera japonica','花蕾或初开的花','寒','甘','肺、心、胃经','清热解毒，疏风散热','痈肿疔疮，痰热咳嗽，中暑热病，温病初期，热毒血痢，痈肿初起，痧疹初起，痈疽疔疮，肺痈，肠痈，乳痈，痄腮，痈疖','每日剂量15~30克，入煎剂','体虚寒者慎用','https://example.com/images/honeysuckle.jpg','2026-11-08 18:10:41','2026-11-08 18:10:41'),(5,'MAT_CHUANXIONG','Ligusticum chuanxiong','根茎','温','辛','肝、胆经','活血行气，祛风止痛','气滞血瘀证，头痛（尤宜于风湿头痛、血瘀头痛、气滞头痛），胁肋疼痛，胃痛，心痛，痛经，脱疽肛肿，跌打损伤','每日剂量3~9克，入煎剂，或入丸、散剂；入细末每次1~2克，吞服','阴虚血燥、经血崩漏、孕妇忌用','https://example.com/images/chuanxiong.jpg','2026-11-08 18:10:41','2026-11-21 15:15:42');
/*!40000 ALTER TABLE `herb_base` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_batch`
--

DROP TABLE IF EXISTS `herb_batch`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_batch` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `material_id` int NOT NULL COMMENT '药材id（逻辑外键->herb_material.id）',
  `batch_no` varchar(50) NOT NULL COMMENT '批次号',
  `origin_id` int DEFAULT NULL COMMENT '本批产地id（逻辑外键->herb_origin.id；NULL=未登记）',
  `supplier_id` int DEFAULT NULL COMMENT '本批供应商id（逻辑外键->supplier.id；NULL=未登记）',
  `batch_status` int NOT NULL DEFAULT '0' COMMENT '批次状态（0=在库,1=已出库,2=已封存,3=已售罄）',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_herb_batch_material_batch` (`material_id`,`batch_no`),
  KEY `idx_herb_batch_origin` (`origin_id`),
  KEY `idx_herb_batch_supplier` (`supplier_id`),
  KEY `idx_herb_batch_status` (`batch_status`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材批次溯源扩展表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_batch`
--

LOCK TABLES `herb_batch` WRITE;
/*!40000 ALTER TABLE `herb_batch` DISABLE KEYS */;
INSERT INTO `herb_batch` VALUES (1,1,'BATCH_RS_202608',1,3,0,'人参；供应商来自采购单 PO_202608003','2026-11-22 11:46:55','2026-11-22 04:38:27'),(2,2,'BATCH_NG_202608',3,1,0,'三七；供应商来自采购单 PO_202608001','2026-11-22 11:46:55','2026-11-22 11:50:22'),(3,3,'BATCH_GJ_202608',NULL,2,0,'枸杞子；暂无品种-产地关联，产地待补录','2026-11-22 11:46:55','2026-11-22 11:50:22'),(4,5,'BATCH_CX_202608',4,1,0,'川芎；供应商来自采购单 PO_202608001','2026-11-22 11:46:55','2026-11-22 11:50:22'),(5,4,'BATCH_JY_202608',2,NULL,0,'金银花；无采购明细，供应商待补录','2026-11-22 11:46:55','2026-11-22 11:50:22');
/*!40000 ALTER TABLE `herb_batch` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_category`
--

DROP TABLE IF EXISTS `herb_category`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_category` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `category_code` varchar(30) NOT NULL COMMENT '分类编码（唯一，接口定位标识）',
  `category_name` varchar(50) NOT NULL COMMENT '分类名称',
  `parent_id` int DEFAULT '0' COMMENT '父分类id（逻辑外键->本表id，0=顶级；由应用层校验存在性）',
  `sort` int DEFAULT '0' COMMENT '排序号（同级分类升序展示）',
  `status` int DEFAULT '0' COMMENT '状态（0=启用，1=停用）',
  `description` varchar(200) DEFAULT NULL COMMENT '分类描述（可空）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间（Base 公共字段）',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间（Base 公共字段）',
  PRIMARY KEY (`id`),
  UNIQUE KEY `category_code` (`category_code`),
  KEY `idx_parent_id` (`parent_id`)
) ENGINE=InnoDB AUTO_INCREMENT=9 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材分类表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_category`
--

LOCK TABLES `herb_category` WRITE;
/*!40000 ALTER TABLE `herb_category` DISABLE KEYS */;
INSERT INTO `herb_category` VALUES (1,'CAT_GEN','根茎类',0,1,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(2,'CAT_FRUIT','果实种子类',0,2,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(3,'CAT_FLOWER','花类',0,3,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(4,'CAT_ANIMAL','动物类',0,4,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(5,'CAT_GEN_GINSENG','人参',1,1,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(6,'CAT_GEN_NOTOGINSENG','三七',1,2,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(7,'CAT_FRUIT_GOJI','枸杞子',2,1,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46'),(8,'CAT_FLOWER_HONEYSUCKLE','金银花',3,1,0,NULL,'2026-10-19 20:16:46','2026-10-19 20:16:46');
/*!40000 ALTER TABLE `herb_category` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_decoction`
--

DROP TABLE IF EXISTS `herb_decoction`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_decoction` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `decoction_code` varchar(30) NOT NULL COMMENT '熬药编号（唯一）',
  `formula_id` int NOT NULL COMMENT '药方id（逻辑外键->herb_formula.id）',
  `formula_name` varchar(50) NOT NULL COMMENT '药方名称快照（防止药方改名影响历史）',
  `portions` int NOT NULL DEFAULT '1' COMMENT '熬药份数（正整数）',
  `operator` varchar(50) DEFAULT NULL COMMENT '操作人',
  `decoction_times` int NOT NULL DEFAULT '1' COMMENT '煎煮次数',
  `water_amount` decimal(12,3) DEFAULT NULL COMMENT '加水量（ml）',
  `yield_amount` decimal(12,3) DEFAULT NULL COMMENT '取汁量（ml）',
  `package_count` int NOT NULL DEFAULT '1' COMMENT '包装份数',
  `status` int NOT NULL DEFAULT '0' COMMENT '状态（0=待确认,1=已确认,2=已取消）',
  `confirm_time` datetime DEFAULT NULL COMMENT '确认时间',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_herb_decoction_code` (`decoction_code`),
  KEY `idx_decoction_formula` (`formula_id`),
  KEY `idx_decoction_status` (`status`),
  KEY `idx_decoction_create_time` (`create_time`)
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='熬药记录主表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_decoction`
--

LOCK TABLES `herb_decoction` WRITE;
/*!40000 ALTER TABLE `herb_decoction` DISABLE KEYS */;
INSERT INTO `herb_decoction` VALUES (1,'D001',1,'参芎补气方',2,'张桂芳',2,1200.000,400.000,4,0,NULL,'示例：待确认，尚未扣库','2026-11-22 13:00:35','2026-11-22 13:03:38'),(2,'D002',3,'银花清热方',1,'李海涛',1,800.000,300.000,2,2,NULL,'示例：已取消，未扣库','2026-11-22 13:00:35','2026-11-22 13:03:38');
/*!40000 ALTER TABLE `herb_decoction` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_decoction_deduction`
--

DROP TABLE IF EXISTS `herb_decoction_deduction`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_decoction_deduction` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `decoction_id` int NOT NULL COMMENT '熬药记录id（逻辑外键->herb_decoction.id）',
  `decoction_item_id` int NOT NULL COMMENT '熬药明细id（逻辑外键->herb_decoction_item.id）',
  `material_id` int NOT NULL COMMENT '药材id（逻辑外键->herb_material.id）',
  `inventory_id` int NOT NULL COMMENT '库存记录id（逻辑外键->inventory.id）',
  `batch_no` varchar(50) NOT NULL COMMENT '批次号快照',
  `quantity` decimal(12,3) NOT NULL COMMENT '扣除数量（库存单位）',
  `unit` varchar(20) NOT NULL COMMENT '库存单位',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_decoction_inventory` (`decoction_id`,`inventory_id`),
  KEY `idx_deduction_decoction` (`decoction_id`),
  KEY `idx_deduction_material` (`material_id`),
  KEY `idx_deduction_inventory` (`inventory_id`)
) ENGINE=InnoDB AUTO_INCREMENT=4 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='熬药扣库明细表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_decoction_deduction`
--

LOCK TABLES `herb_decoction_deduction` WRITE;
/*!40000 ALTER TABLE `herb_decoction_deduction` DISABLE KEYS */;
/*!40000 ALTER TABLE `herb_decoction_deduction` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_decoction_item`
--

DROP TABLE IF EXISTS `herb_decoction_item`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_decoction_item` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `decoction_id` int NOT NULL COMMENT '熬药记录id（逻辑外键->herb_decoction.id）',
  `material_id` int NOT NULL COMMENT '药材id（逻辑外键->herb_material.id）',
  `material_name` varchar(50) DEFAULT NULL COMMENT '药材名称快照',
  `dosage_per_portion` decimal(12,3) NOT NULL COMMENT '每份剂量（来自药方）',
  `total_dosage` decimal(12,3) NOT NULL COMMENT '总剂量（每份剂量×份数）',
  `unit` varchar(20) NOT NULL DEFAULT 'g' COMMENT '单位',
  `usage_text` varchar(200) DEFAULT NULL COMMENT '特殊煎法',
  `sort_no` int NOT NULL DEFAULT '0' COMMENT '排序号',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_decoction_material` (`decoction_id`,`material_id`),
  KEY `idx_decoction_item_material` (`material_id`)
) ENGINE=InnoDB AUTO_INCREMENT=9 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='熬药明细快照表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_decoction_item`
--

LOCK TABLES `herb_decoction_item` WRITE;
/*!40000 ALTER TABLE `herb_decoction_item` DISABLE KEYS */;
INSERT INTO `herb_decoction_item` VALUES (1,1,1,'人参',6.000,12.000,'g','另煎兑服',1,'2026-11-22 13:00:35','2026-11-22 13:03:42'),(2,1,5,'川芎',9.000,18.000,'g','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:42'),(3,1,3,'枸杞子',15.000,30.000,'g','同煎',3,'2026-11-22 13:00:35','2026-11-22 13:03:42'),(4,2,4,'金银花',12.000,12.000,'g','后下',1,'2026-11-22 13:00:35','2026-11-22 13:03:42'),(5,2,3,'枸杞子',10.000,10.000,'g','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:42');
/*!40000 ALTER TABLE `herb_decoction_item` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_formula`
--

DROP TABLE IF EXISTS `herb_formula`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_formula` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `formula_code` varchar(30) NOT NULL COMMENT '药方编号（唯一）',
  `formula_name` varchar(50) NOT NULL COMMENT '药方名称',
  `alias` varchar(100) DEFAULT NULL COMMENT '别名',
  `efficacy` varchar(200) DEFAULT NULL COMMENT '功效',
  `usage_dosage` varchar(200) DEFAULT NULL COMMENT '用法用量（煎服方法）',
  `contraindication` varchar(200) DEFAULT NULL COMMENT '禁忌',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `status` int NOT NULL DEFAULT '0' COMMENT '状态（0=启用,1=停用）',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_herb_formula_code` (`formula_code`),
  KEY `idx_herb_formula_status` (`status`),
  KEY `idx_herb_formula_name` (`formula_name`)
) ENGINE=InnoDB AUTO_INCREMENT=7 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药方模板主表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_formula`
--

LOCK TABLES `herb_formula` WRITE;
/*!40000 ALTER TABLE `herb_formula` DISABLE KEYS */;
INSERT INTO `herb_formula` VALUES (1,'F001','参芎补气方','参芎汤','补气活血','每日1剂，水煎分2次温服','孕妇慎用','示例药方：常规克单位',0,'2026-11-22 13:00:35','2026-11-22 13:02:39'),(2,'F002','三七化瘀方','化瘀汤','活血化瘀','研粉冲服或水煎','孕妇忌用','示例药方：使用钱单位，验证换算',0,'2026-11-22 13:00:35','2026-11-22 13:02:39'),(3,'F003','银花清热方','清热饮','清热解毒','后下，水煎分2次温服','脾胃虚寒者慎用','示例药方：清热类',0,'2026-11-22 13:00:35','2026-11-22 13:02:39'),(4,'F004','杞芎片剂方',NULL,'养血明目','水煎温服',NULL,'示例药方：使用片单位，已停用',1,'2026-11-22 13:00:35','2026-11-22 13:02:39');
/*!40000 ALTER TABLE `herb_formula` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_formula_item`
--

DROP TABLE IF EXISTS `herb_formula_item`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_formula_item` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `formula_id` int NOT NULL COMMENT '药方id（逻辑外键->herb_formula.id）',
  `material_id` int NOT NULL COMMENT '药材id（逻辑外键->herb_material.id）',
  `dosage` decimal(12,3) NOT NULL COMMENT '每份剂量',
  `unit` varchar(20) NOT NULL DEFAULT 'g' COMMENT '单位（需存在换算规则）',
  `usage_text` varchar(200) DEFAULT NULL COMMENT '特殊煎法（先煎/后下/另煎等）',
  `sort_no` int NOT NULL DEFAULT '0' COMMENT '排序号',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_formula_material` (`formula_id`,`material_id`),
  KEY `idx_formula_item_material` (`material_id`)
) ENGINE=InnoDB AUTO_INCREMENT=13 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药方明细表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_formula_item`
--

LOCK TABLES `herb_formula_item` WRITE;
/*!40000 ALTER TABLE `herb_formula_item` DISABLE KEYS */;
INSERT INTO `herb_formula_item` VALUES (1,1,1,6.000,'g','另煎兑服',1,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(2,1,5,9.000,'g','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(3,1,3,15.000,'g','同煎',3,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(4,2,2,2.000,'钱','研粉冲服',1,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(5,2,5,3.000,'钱','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(6,3,4,12.000,'g','后下',1,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(7,3,3,10.000,'g','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(8,4,5,6.000,'片','同煎',1,'2026-11-22 13:00:35','2026-11-22 13:03:00'),(9,4,3,20.000,'g','同煎',2,'2026-11-22 13:00:35','2026-11-22 13:03:00');
/*!40000 ALTER TABLE `herb_formula_item` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_material`
--

DROP TABLE IF EXISTS `herb_material`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_material` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `material_code` varchar(30) NOT NULL COMMENT '品种编码（唯一，接口定位标识）',
  `material_name` varchar(50) NOT NULL COMMENT '品种名称',
  `category_id` int NOT NULL DEFAULT '0' COMMENT '逻辑外键->herb_category.id（0=未归类；由应用层校验存在性）',
  `description` varchar(200) DEFAULT NULL COMMENT '品种描述（可空）',
  `status` int NOT NULL DEFAULT '0' COMMENT '状态（0=启用，1=停用）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间（Base 公共字段）',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间（Base 公共字段）',
  PRIMARY KEY (`id`),
  UNIQUE KEY `material_code` (`material_code`),
  KEY `idx_category_id` (`category_id`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材品种表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_material`
--

LOCK TABLES `herb_material` WRITE;
/*!40000 ALTER TABLE `herb_material` DISABLE KEYS */;
INSERT INTO `herb_material` VALUES (1,'MAT_GINSENG','人参',5,'五加科人参属，大补元气',0,'2026-10-19 20:16:59','2026-10-19 20:16:59'),(2,'MAT_NOTOGINSENG','三七',6,'五加科人参属三七，散瘀止血',0,'2026-10-19 20:16:59','2026-10-19 20:16:59'),(3,'MAT_GOJI','枸杞子',7,'茄科枸杞，滋补肝肾',0,'2026-10-19 20:16:59','2026-10-19 20:16:59'),(4,'MAT_HONEYSUCKLE','金银花',8,'忍冬科，清热解毒',0,'2026-10-19 20:16:59','2026-10-19 20:16:59'),(5,'MAT_CHUANXIONG','川芎',1,'伞形科川芎，活血行气',0,'2026-10-19 20:16:59','2026-10-19 20:16:59');
/*!40000 ALTER TABLE `herb_material` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_origin`
--

DROP TABLE IF EXISTS `herb_origin`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_origin` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `origin_code` varchar(30) NOT NULL COMMENT '产区编码（唯一，接口定位标识）',
  `origin_name` varchar(50) NOT NULL COMMENT '产区名称',
  `province` varchar(50) DEFAULT NULL COMMENT '所属省份（可空）',
  `location` varchar(200) DEFAULT NULL COMMENT '地理位置（可空）',
  `climate` varchar(200) DEFAULT NULL COMMENT '气候特征（可空）',
  `soil` varchar(200) DEFAULT NULL COMMENT '土壤条件（可空）',
  `description` varchar(200) DEFAULT NULL COMMENT '产区描述（可空）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间（Base 公共字段）',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间（Base 公共字段）',
  PRIMARY KEY (`id`),
  UNIQUE KEY `origin_code` (`origin_code`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材产地表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_origin`
--

LOCK TABLES `herb_origin` WRITE;
/*!40000 ALTER TABLE `herb_origin` DISABLE KEYS */;
INSERT INTO `herb_origin` VALUES (1,'ORI_JL','吉林长白山产区','吉林',NULL,NULL,NULL,'人参、五味子等道地药材核心产区','2026-10-19 20:16:43','2026-10-19 20:16:43'),(2,'ORI_HN','河南怀药产区','河南',NULL,NULL,NULL,'怀地黄、怀山药、怀牛膝、怀菊花（四大怀药）产地','2026-10-19 20:16:43','2026-10-19 20:16:43'),(3,'ORI_YN','云南云药产区','云南',NULL,NULL,NULL,'三七、茯苓、滇重楼等云药主产区','2026-10-19 20:16:43','2026-10-19 20:16:43'),(4,'ORI_SC','四川川药产区','四川',NULL,NULL,NULL,'川芎、川贝母、附子等川药主产区','2026-10-19 20:16:43','2026-10-19 20:16:43'),(5,'ORI_AH','安徽亳州产区','安徽',NULL,NULL,NULL,'全国最大中药材集散地，亳白芍、亳菊原产地','2026-10-19 20:16:43','2026-10-19 20:16:43');
/*!40000 ALTER TABLE `herb_origin` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_origin_material`
--

DROP TABLE IF EXISTS `herb_origin_material`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_origin_material` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `origin_id` int NOT NULL COMMENT '逻辑外键->herb_origin.id',
  `material_id` int NOT NULL COMMENT '逻辑外键->herb_material.id',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间（Base 公共字段）',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间（Base 公共字段）',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_origin_material` (`origin_id`,`material_id`),
  KEY `idx_material_id` (`material_id`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='药材产地-品种关联表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_origin_material`
--

LOCK TABLES `herb_origin_material` WRITE;
/*!40000 ALTER TABLE `herb_origin_material` DISABLE KEYS */;
INSERT INTO `herb_origin_material` VALUES (1,1,1,'2026-11-21 09:27:24','2026-11-21 09:27:24'),(2,3,2,'2026-10-19 20:17:08','2026-10-19 20:17:08'),(3,4,5,'2026-10-19 20:17:08','2026-10-19 20:17:08'),(4,2,4,'2026-10-19 20:17:08','2026-10-19 20:17:08');
/*!40000 ALTER TABLE `herb_origin_material` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `herb_unit_conversion`
--

DROP TABLE IF EXISTS `herb_unit_conversion`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `herb_unit_conversion` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `material_id` int NOT NULL DEFAULT '0' COMMENT '药材id（0=全局规则；逻辑外键->herb_material.id）',
  `from_unit` varchar(20) NOT NULL COMMENT '源单位',
  `to_unit` varchar(20) NOT NULL COMMENT '目标单位',
  `factor` decimal(20,10) NOT NULL COMMENT '换算系数：1 源单位 = factor 目标单位',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_unit_conversion` (`material_id`,`from_unit`,`to_unit`),
  KEY `idx_unit_conversion_from` (`from_unit`),
  KEY `idx_unit_conversion_to` (`to_unit`)
) ENGINE=InnoDB AUTO_INCREMENT=106 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='单位换算规则表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `herb_unit_conversion`
--

LOCK TABLES `herb_unit_conversion` WRITE;
/*!40000 ALTER TABLE `herb_unit_conversion` DISABLE KEYS */;
INSERT INTO `herb_unit_conversion` VALUES (1,0,'g','g',1.0000000000,'同单位兜底规则','2026-11-22 13:00:35','2026-11-22 13:02:03'),(2,0,'kg','g',1000.0000000000,'千克 -> 克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(3,0,'g','kg',0.0010000000,'克 -> 千克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(4,0,'mg','g',0.0010000000,'毫克 -> 克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(5,0,'g','mg',1000.0000000000,'克 -> 毫克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(6,0,'克','g',1.0000000000,'中文单位：克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(7,0,'千克','g',1000.0000000000,'中文单位：千克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(8,0,'公斤','g',1000.0000000000,'中文单位：公斤','2026-11-22 13:00:35','2026-11-22 13:02:03'),(9,0,'斤','g',500.0000000000,'现代制：1斤=500g','2026-11-22 13:00:35','2026-11-22 13:02:03'),(10,0,'两','g',50.0000000000,'现代制：1两=50g','2026-11-22 13:00:35','2026-11-22 13:02:03'),(11,0,'钱','g',5.0000000000,'现代制：1钱=5g','2026-11-22 13:00:35','2026-11-22 13:02:03'),(12,0,'分','g',0.5000000000,'现代制：1分=0.5g','2026-11-22 13:00:35','2026-11-22 13:02:03'),(13,0,'斤','kg',0.5000000000,'斤 -> 千克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(14,0,'两','kg',0.0500000000,'两 -> 千克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(15,0,'钱','kg',0.0050000000,'钱 -> 千克','2026-11-22 13:00:35','2026-11-22 13:02:03'),(101,5,'片','g',3.0000000000,'川芎：1片约3g（示例，按实际修改）','2026-11-22 13:00:35','2026-11-22 13:02:06'),(102,5,'g','片',0.3333333333,'川芎：1g约0.3333片（示例）','2026-11-22 13:00:35','2026-11-22 13:02:06'),(103,3,'粒','g',0.0500000000,'枸杞子：1粒约0.05g（示例，按实际修改）','2026-11-22 13:00:35','2026-11-22 13:02:06'),(104,3,'g','粒',20.0000000000,'枸杞子：1g约20粒（示例）','2026-11-22 13:00:35','2026-11-22 13:02:06');
/*!40000 ALTER TABLE `herb_unit_conversion` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `inventory`
--

DROP TABLE IF EXISTS `inventory`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `inventory` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `material_id` int NOT NULL COMMENT '逻辑外键->herb_material.id',
  `batch_no` varchar(50) NOT NULL COMMENT '批次号',
  `quantity` decimal(12,3) NOT NULL DEFAULT '0.000' COMMENT '当前库存数量',
  `available_quantity` decimal(12,3) NOT NULL DEFAULT '0.000' COMMENT '可用数量',
  `unit` varchar(20) NOT NULL COMMENT '单位',
  `unit_price` decimal(12,4) DEFAULT '0.0000' COMMENT '单价',
  `in_date` datetime DEFAULT NULL COMMENT '入库日期',
  `expiry_date` date DEFAULT NULL COMMENT '有效期至',
  `location` varchar(100) DEFAULT NULL COMMENT '库位',
  `status` int DEFAULT '0' COMMENT '库存状态（0=正常,1=预警,2=缺货）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_material_batch` (`material_id`,`batch_no`),
  KEY `idx_material_id` (`material_id`),
  KEY `idx_batch_no` (`batch_no`),
  KEY `idx_status` (`status`)
) ENGINE=InnoDB AUTO_INCREMENT=12 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='库存表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `inventory`
--

LOCK TABLES `inventory` WRITE;
/*!40000 ALTER TABLE `inventory` DISABLE KEYS */;
INSERT INTO `inventory` VALUES (1,1,'BATCH_RS_202608',50.000,10.000,'kg',300.0000,'2026-08-01 08:00:00','2028-07-31','A-01-01',0,'2026-11-08 18:10:41','2026-11-22 05:16:05'),(2,2,'BATCH_NG_202608',50.000,20.000,'kg',200.0000,'2026-08-05 09:00:00','2028-05-31','A-01-02',0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,3,'BATCH_GJ_202608',100.000,50.000,'kg',86.0000,'2026-08-10 10:30:00','2028-06-30','A-02-01',0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,5,'BATCH_CX_202608',100.000,70.000,'kg',152.0000,'2026-08-15 14:00:00','2028-07-14','A-02-02',0,'2026-11-08 18:10:41','2026-11-22 05:16:05'),(5,4,'BATCH_JY_202608',80.000,80.000,'kg',120.0000,'2026-08-10 11:00:00','2028-08-09','A-03-01',0,'2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `inventory` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `prescription`
--

DROP TABLE IF EXISTS `prescription`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `prescription` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `prescription_code` varchar(30) NOT NULL COMMENT '处方编号（唯一）',
  `patient_name` varchar(50) NOT NULL COMMENT '患者姓名',
  `patient_phone` varchar(20) DEFAULT NULL COMMENT '患者电话',
  `doctor_name` varchar(50) DEFAULT NULL COMMENT '开方医生',
  `pharmacist_name` varchar(50) DEFAULT NULL COMMENT '调剂药师（NULL=待分配）',
  `status` int NOT NULL DEFAULT '0' COMMENT '状态（0=待调剂,1=调剂中,2=已完成,3=已取消）',
  `total_amount` decimal(12,2) NOT NULL DEFAULT '0.00' COMMENT '处方金额（明细汇总）',
  `prescribed_at` datetime NOT NULL COMMENT '开方时间',
  `completed_at` datetime DEFAULT NULL COMMENT '完成时间',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_prescription_code` (`prescription_code`),
  KEY `idx_prescription_status` (`status`),
  KEY `idx_prescription_prescribed_at` (`prescribed_at`)
) ENGINE=InnoDB AUTO_INCREMENT=12 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='处方主表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `prescription`
--

LOCK TABLES `prescription` WRITE;
/*!40000 ALTER TABLE `prescription` DISABLE KEYS */;
INSERT INTO `prescription` VALUES (1,'RX20261012001','王建国','13800001001','李明远',NULL,0,186.50,'2026-10-12 09:20:00',NULL,'示例处方：待调剂','2026-11-22 11:46:58','2026-11-22 11:48:25'),(2,'RX20261012002','刘秀英','13800001002','李明远','张桂芳',1,132.00,'2026-10-12 09:45:00',NULL,'示例处方：调剂中','2026-11-22 11:46:58','2026-11-22 11:48:25'),(3,'RX20261011018','陈志强','13800001003','赵慧敏','张桂芳',2,224.80,'2026-10-11 15:02:00','2026-10-11 16:10:00','示例处方：已完成','2026-11-22 11:46:58','2026-11-22 11:48:25'),(4,'RX20261011012','周晓琳','13800001004','赵慧敏','李海涛',2,98.60,'2026-10-11 11:30:00','2026-10-11 12:05:00','示例处方：已完成','2026-11-22 11:46:58','2026-11-22 11:48:25'),(5,'RX20261011005','吴天成','13800001005','李明远','李海涛',3,154.20,'2026-10-11 09:10:00',NULL,'示例处方：已取消','2026-11-22 11:46:58','2026-11-22 11:48:25'),(6,'RX20261010021','孙丽娟','13800001006','王海燕','张桂芳',2,168.00,'2026-10-10 16:40:00','2026-10-10 17:20:00','示例处方：已完成','2026-11-22 11:46:58','2026-11-22 11:48:25'),(7,'RX20261010009','郑浩','13800001007','王海燕',NULL,0,120.40,'2026-10-10 10:05:00',NULL,'示例处方：待调剂','2026-11-22 11:46:58','2026-11-22 11:48:25'),(8,'RX20261009016','黄春梅','13800001008','赵慧敏','李海涛',1,205.70,'2026-10-09 14:22:00',NULL,'示例处方：调剂中','2026-11-22 11:46:58','2026-11-22 11:48:25');
/*!40000 ALTER TABLE `prescription` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `prescription_item`
--

DROP TABLE IF EXISTS `prescription_item`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `prescription_item` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `prescription_id` int NOT NULL COMMENT '处方id（逻辑外键->prescription.id）',
  `material_id` int NOT NULL COMMENT '药材id（逻辑外键->herb_material.id）',
  `dosage` decimal(12,3) NOT NULL COMMENT '剂量',
  `unit` varchar(20) NOT NULL DEFAULT 'g' COMMENT '单位',
  `unit_price` decimal(12,4) NOT NULL DEFAULT '0.0000' COMMENT '单价',
  `amount` decimal(12,2) NOT NULL DEFAULT '0.00' COMMENT '小计金额（剂量×单价）',
  `usage_text` varchar(200) DEFAULT NULL COMMENT '用法（先煎/后下/另煎等）',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_prescription_material` (`prescription_id`,`material_id`),
  KEY `idx_prescription_item_material` (`material_id`)
) ENGINE=InnoDB AUTO_INCREMENT=31 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='处方明细表（逻辑外键，无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `prescription_item`
--

LOCK TABLES `prescription_item` WRITE;
/*!40000 ALTER TABLE `prescription_item` DISABLE KEYS */;
INSERT INTO `prescription_item` VALUES (1,1,1,6.000,'g',12.0000,72.00,'另煎兑服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(2,1,3,15.000,'g',2.5000,37.50,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(3,1,5,9.000,'g',3.0000,27.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(4,1,4,10.000,'g',5.0000,50.00,'后下','2026-11-22 11:46:58','2026-11-22 11:49:37'),(5,2,2,6.000,'g',10.0000,60.00,'研粉冲服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(6,2,3,12.000,'g',2.5000,30.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(7,2,5,14.000,'g',3.0000,42.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(8,3,1,8.000,'g',12.0000,96.00,'另煎兑服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(9,3,2,4.000,'g',10.0000,40.00,'研粉冲服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(10,3,3,15.000,'g',2.5000,37.50,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(11,3,5,17.100,'g',3.0000,51.30,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(12,4,3,20.000,'g',2.5000,50.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(13,4,4,6.000,'g',5.0000,30.00,'后下','2026-11-22 11:46:58','2026-11-22 11:49:37'),(14,4,5,6.200,'g',3.0000,18.60,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(15,5,1,6.000,'g',12.0000,72.00,'另煎兑服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(16,5,2,5.000,'g',10.0000,50.00,'研粉冲服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(17,5,3,12.880,'g',2.5000,32.20,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(18,6,1,7.000,'g',12.0000,84.00,'另煎兑服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(19,6,3,20.000,'g',2.5000,50.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(20,6,4,6.800,'g',5.0000,34.00,'后下','2026-11-22 11:46:58','2026-11-22 11:49:37'),(21,7,2,6.000,'g',10.0000,60.00,'研粉冲服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(22,7,3,16.000,'g',2.5000,40.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(23,7,5,6.800,'g',3.0000,20.40,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37'),(24,8,1,9.000,'g',12.0000,108.00,'另煎兑服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(25,8,2,5.000,'g',10.0000,50.00,'研粉冲服','2026-11-22 11:46:58','2026-11-22 11:49:37'),(26,8,4,7.140,'g',5.0000,35.70,'后下','2026-11-22 11:46:58','2026-11-22 11:49:37'),(27,8,5,4.000,'g',3.0000,12.00,'同煎','2026-11-22 11:46:58','2026-11-22 11:49:37');
/*!40000 ALTER TABLE `prescription_item` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `purchase_item`
--

DROP TABLE IF EXISTS `purchase_item`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `purchase_item` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `order_id` int NOT NULL COMMENT '逻辑外键->purchase_order.id',
  `material_id` int NOT NULL COMMENT '逻辑外键->herb_material.id',
  `quantity` decimal(12,3) NOT NULL COMMENT '采购数量',
  `unit` varchar(20) NOT NULL COMMENT '单位（kg/g/袋/箱等）',
  `unit_price` decimal(12,4) NOT NULL COMMENT '单价',
  `total_price` decimal(12,4) NOT NULL COMMENT '小计金额',
  `batch_no` varchar(50) DEFAULT NULL COMMENT '批次号',
  `production_date` date DEFAULT NULL COMMENT '生产日期',
  `expiry_date` date DEFAULT NULL COMMENT '有效期至',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  KEY `idx_order_id` (`order_id`),
  KEY `idx_material_id` (`material_id`),
  KEY `idx_batch_no` (`batch_no`)
) ENGINE=InnoDB AUTO_INCREMENT=7 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='采购明细表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `purchase_item`
--

LOCK TABLES `purchase_item` WRITE;
/*!40000 ALTER TABLE `purchase_item` DISABLE KEYS */;
INSERT INTO `purchase_item` VALUES (1,1,2,50.000,'kg',200.0000,10000.0000,'BATCH_NG_202608','2026-06-01','2028-05-31','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,1,5,25.000,'kg',100.0000,2500.0000,'BATCH_CX_202608','2026-05-15','2028-04-30','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,2,3,100.000,'kg',86.0000,8600.0000,'BATCH_GJ_202608','2026-07-01','2028-06-30','2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,3,5,100.000,'kg',152.0000,15200.0000,'BATCH_CX_202608B','2026-07-15','2028-07-14','2026-11-08 18:10:41','2026-11-08 18:10:41'),(5,3,1,50.000,'kg',300.0000,15000.0000,'BATCH_RS_202608','2026-08-01','2028-07-31','2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `purchase_item` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `purchase_order`
--

DROP TABLE IF EXISTS `purchase_order`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `purchase_order` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `order_code` varchar(30) NOT NULL COMMENT '采购单号（唯一）',
  `supplier_id` int NOT NULL COMMENT '逻辑外键->supplier.id',
  `purchase_date` datetime NOT NULL COMMENT '采购日期',
  `total_amount` decimal(12,2) NOT NULL DEFAULT '0.00' COMMENT '订单总金额',
  `status` int DEFAULT '0' COMMENT '订单状态（0=待审核,1=已审核,2=已入库,3=已取消）',
  `handler` varchar(50) DEFAULT NULL COMMENT '经手人',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `order_code` (`order_code`),
  KEY `idx_supplier_id` (`supplier_id`),
  KEY `idx_status` (`status`)
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='采购订单表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `purchase_order`
--

LOCK TABLES `purchase_order` WRITE;
/*!40000 ALTER TABLE `purchase_order` DISABLE KEYS */;
INSERT INTO `purchase_order` VALUES (1,'PO_202608001',1,'2026-08-05 09:00:00',12500.00,2,'张伟','三七批量采购，云南主产区直供','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'PO_202608002',2,'2026-08-10 10:30:00',8600.00,2,'李悦','枸杞子采购，河南怀药','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'PO_202608003',3,'2026-08-15 14:00:00',15200.00,1,'王芳','川芎待审核，四川川药','2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `purchase_order` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `quality_inspection`
--

DROP TABLE IF EXISTS `quality_inspection`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `quality_inspection` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `inspection_code` varchar(30) NOT NULL COMMENT '检验单号（唯一）',
  `material_id` int NOT NULL COMMENT '逻辑外键->herb_material.id',
  `batch_no` varchar(50) NOT NULL COMMENT '检验批次号',
  `inspection_item` varchar(100) NOT NULL COMMENT '检验项目（如 农残、重金属、硫磺含量）',
  `result` varchar(200) DEFAULT NULL COMMENT '检验结果',
  `qualified` int DEFAULT '0' COMMENT '是否合格（0=不合格,1=合格）',
  `inspector` varchar(50) DEFAULT NULL COMMENT '检验人',
  `inspection_date` datetime DEFAULT NULL COMMENT '检验日期',
  `certificate_no` varchar(100) DEFAULT NULL COMMENT '检验证书编号',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `inspection_code` (`inspection_code`),
  KEY `idx_material_id` (`material_id`),
  KEY `idx_batch_no` (`batch_no`),
  KEY `idx_qualified` (`qualified`)
) ENGINE=InnoDB AUTO_INCREMENT=8 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='质量检验表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `quality_inspection`
--

LOCK TABLES `quality_inspection` WRITE;
/*!40000 ALTER TABLE `quality_inspection` DISABLE KEYS */;
INSERT INTO `quality_inspection` VALUES (1,'QC_202608001',1,'BATCH_RS_202608','农残','未检出超标农药残留',1,'陈明','2026-08-06 10:00:00','QC-2026-001','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'QC_202608002',2,'BATCH_NG_202608','重金属（铅、汞、砷、镉）','各重金属含量均在限量内',1,'陈明','2026-08-06 11:00:00','QC-2026-002','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'QC_202608003',3,'BATCH_GJ_202608','硫磺含量','未检出硫磺熏硫',1,'陈明','2026-08-11 09:00:00','QC-2026-003','2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,'QC_202608004',5,'BATCH_CX_202608','有效成分（川芎嗪）','含量符合药典标准',1,'陈明','2026-08-16 14:00:00','QC-2026-004','2026-11-08 18:10:41','2026-11-08 18:10:41'),(5,'QC_202608005',4,'BATCH_JY_202608','微生物限度','菌落总数符合标准',1,'陈明','2026-08-11 16:00:00','QC-2026-005','2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `quality_inspection` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sale_item`
--

DROP TABLE IF EXISTS `sale_item`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sale_item` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `order_id` int NOT NULL COMMENT '逻辑外键->sale_order.id',
  `material_id` int NOT NULL COMMENT '逻辑外键->herb_material.id',
  `quantity` decimal(12,3) NOT NULL COMMENT '销售数量',
  `unit` varchar(20) NOT NULL COMMENT '单位',
  `unit_price` decimal(12,4) NOT NULL COMMENT '单价',
  `total_price` decimal(12,4) NOT NULL COMMENT '小计金额',
  `batch_no` varchar(50) DEFAULT NULL COMMENT '出库批次号',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  KEY `idx_order_id` (`order_id`),
  KEY `idx_material_id` (`material_id`),
  KEY `idx_batch_no` (`batch_no`)
) ENGINE=InnoDB AUTO_INCREMENT=18 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='销售明细表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sale_item`
--

LOCK TABLES `sale_item` WRITE;
/*!40000 ALTER TABLE `sale_item` DISABLE KEYS */;
INSERT INTO `sale_item` VALUES (1,1,2,30.000,'kg',500.0000,15000.0000,'BATCH_NG_202608','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,2,3,50.000,'kg',86.0000,4300.0000,'BATCH_GJ_202608','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,3,1,40.000,'kg',400.0000,16000.0000,'BATCH_RS_202608','2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,3,5,30.000,'kg',226.6667,6800.0000,'BATCH_CX_202608B','2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `sale_item` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sale_order`
--

DROP TABLE IF EXISTS `sale_order`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sale_order` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `order_code` varchar(30) NOT NULL COMMENT '销售单号（唯一）',
  `customer_id` int NOT NULL COMMENT '逻辑外键->customer.id',
  `sale_date` datetime NOT NULL COMMENT '销售日期',
  `total_amount` decimal(12,2) NOT NULL DEFAULT '0.00' COMMENT '订单总金额',
  `status` int DEFAULT '0' COMMENT '订单状态（0=待出库,1=已出库,2=已取消）',
  `handler` varchar(50) DEFAULT NULL COMMENT '经手人',
  `remarks` varchar(200) DEFAULT NULL COMMENT '备注',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `order_code` (`order_code`),
  KEY `idx_customer_id` (`customer_id`),
  KEY `idx_status` (`status`)
) ENGINE=InnoDB AUTO_INCREMENT=15 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='销售订单表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sale_order`
--

LOCK TABLES `sale_order` WRITE;
/*!40000 ALTER TABLE `sale_order` DISABLE KEYS */;
INSERT INTO `sale_order` VALUES (1,'SO_202608001',1,'2026-08-20 11:00:00',15000.00,1,'张伟','北京同仁堂批量采购，三七','2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'SO_202608002',2,'2026-08-22 15:30:00',4300.00,1,'李悦','上海老号，枸杞子','2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'SO_202608003',3,'2026-08-25 09:30:00',22800.00,0,'王芳','广州白云山，待出库','2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `sale_order` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `supplier`
--

DROP TABLE IF EXISTS `supplier`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `supplier` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id（自增）',
  `supplier_code` varchar(30) NOT NULL COMMENT '供应商编码（唯一）',
  `supplier_name` varchar(100) NOT NULL COMMENT '供应商名称',
  `contact_person` varchar(50) DEFAULT NULL COMMENT '联系人',
  `phone` varchar(20) DEFAULT NULL COMMENT '联系电话',
  `address` varchar(200) DEFAULT NULL COMMENT '地址',
  `qualification` varchar(100) DEFAULT NULL COMMENT '资质证书（GAP/有机认证等）',
  `level` int DEFAULT '0' COMMENT '供应商等级（0=普通,1=重点,2=战略）',
  `credit_score` int DEFAULT '100' COMMENT '信用评分',
  `status` int DEFAULT '0' COMMENT '状态（0=启用,1=停用）',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `supplier_code` (`supplier_code`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='供应商表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `supplier`
--

LOCK TABLES `supplier` WRITE;
/*!40000 ALTER TABLE `supplier` DISABLE KEYS */;
INSERT INTO `supplier` VALUES (1,'SUP_001','云南云药生物科技有限公司','李经理','13800000010','云南省昆明市呈贡区','GAP认证基地',2,95,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(2,'SUP_002','河南怀药贸易有限公司','王总监','13800000011','河南省焦作市博爱县','道地药材认证',1,90,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(3,'SUP_003','四川川药种植合作社','张负责人','13800000012','四川省成都市温江区','有机认证',1,88,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(4,'SUP_004','安徽亳州药材市场','赵老板','13800000013','安徽省亳州市谯城区','集散地商户',0,85,0,'2026-11-08 18:10:41','2026-11-08 18:10:41'),(5,'SUP_005','吉林长白山药业','孙主管','13800000014','吉林省延边州','GAP认证基地',2,92,0,'2026-11-08 18:10:41','2026-11-08 18:10:41');
/*!40000 ALTER TABLE `supplier` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_role`
--

DROP TABLE IF EXISTS `sys_role`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_role` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `roleCode` varchar(50) DEFAULT NULL COMMENT '角色编码',
  `roleName` varchar(50) DEFAULT NULL COMMENT '角色名称',
  `description` varchar(200) DEFAULT NULL COMMENT '角色描述',
  `permissions` varchar(500) DEFAULT '' COMMENT '权限编码，逗号分隔',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `roleCode` (`roleCode`)
) ENGINE=InnoDB AUTO_INCREMENT=4 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='角色表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_role`
--

LOCK TABLES `sys_role` WRITE;
/*!40000 ALTER TABLE `sys_role` DISABLE KEYS */;
INSERT INTO `sys_role` VALUES (1,'admin','超级管理员','内置角色，拥有全部权限，不可删除','*','2026-10-19 20:15:59','2026-10-19 20:15:59'),(2,'user','普通用户','默认注册用户角色','','2026-10-19 20:15:59','2026-10-19 20:15:59'),(3,'herb_manager','中药管理专员','负责中药、分类与产地域数据维护','herb:manage,category:manage,origin:manage','2026-10-19 20:15:59','2026-10-19 20:15:59');
/*!40000 ALTER TABLE `sys_role` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_store`
--

DROP TABLE IF EXISTS `sys_store`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_store` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `store_code` varchar(30) NOT NULL COMMENT '门店编码（唯一）',
  `store_name` varchar(100) NOT NULL COMMENT '门店名称',
  `address` varchar(200) DEFAULT NULL COMMENT '门店地址',
  `manager_user_id` int DEFAULT NULL COMMENT '店长用户id（逻辑外键->sys_user.id）',
  `status` int NOT NULL DEFAULT '0' COMMENT '状态（0=启用,1=停用）',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `store_code` (`store_code`),
  KEY `idx_store_status` (`status`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='门店档案表（用户所属门店的数据源）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_store`
--

LOCK TABLES `sys_store` WRITE;
/*!40000 ALTER TABLE `sys_store` DISABLE KEYS */;
INSERT INTO `sys_store` VALUES (1,'HQ','总部','总部办公区',1,0,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(2,'HQ_WH','总部仓库','总部仓储中心',2,0,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(3,'EAST','东城门店','东城区示范门店',3,0,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(4,'WEST','西城门店','西城区示范门店',4,0,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(5,'SOUTH','南城门店','南城区示范门店',5,0,'2026-11-21 23:48:48','2026-11-21 23:48:48');
/*!40000 ALTER TABLE `sys_store` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_user`
--

DROP TABLE IF EXISTS `sys_user`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_user` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `username` varchar(255) NOT NULL COMMENT '用户名唯一',
  `password` varchar(255) NOT NULL COMMENT '密码(bcrypt哈希)',
  `email` varchar(255) DEFAULT NULL COMMENT '邮箱',
  `phone` varchar(20) DEFAULT NULL COMMENT '手机号',
  `status` int DEFAULT '1' COMMENT '状态,1=正常,其他=禁用',
  `name` varchar(255) DEFAULT NULL COMMENT '真实姓名',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `username` (`username`),
  UNIQUE KEY `email` (`email`),
  UNIQUE KEY `phone` (`phone`)
) ENGINE=InnoDB AUTO_INCREMENT=10 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='用户表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_user`
--

LOCK TABLES `sys_user` WRITE;
/*!40000 ALTER TABLE `sys_user` DISABLE KEYS */;
INSERT INTO `sys_user` VALUES (1,'admin','$2b$12$G0teg5PyoArgwf.lQp90Mu7Gp7rPwBU3.Ngbuvmmdm0I5EPSAA5I.','admin@herb.com','13800000001',1,'超级管理员','2026-08-01 09:00:00','2026-08-01 09:00:00'),(2,'zhangwei','$2b$12$jSRYvuROwYQO9sjwrPLr5uLXMPjkm0DCUcNPzIVJtcNYF9RPuDv6e','zhangwei@herb.com','13800000002',1,'张伟','2026-08-03 10:30:00','2026-08-03 10:30:00'),(3,'liyue','$2b$12$WRdYWRZ.uDDnXUANU26n7.Ljj/gqjJfDKWbShQQ4RpoXsJ9PgQZMS','liyue@herb.com','13800000003',1,'李悦','2026-08-05 14:20:00','2026-11-21 16:13:17'),(4,'wangfang','$2b$12$KZVbsjo6K4bGGtGTE7engulzG7eC9KxIbAxcxKMXN0us2dyO7V23m','wangfang@herb.com','13800000004',1,'王芳','2026-08-10 11:00:00','2026-08-10 11:00:00'),(5,'chenming','$2b$12$364We171fhJOSmbhUJm/lehjysdEOIgz1itGjPo.ioOErtdftjD4S','chenming@herb.com','13800000005',0,'陈明','2026-08-12 16:45:00','2026-08-12 16:45:00'),(6,'zhaolang','$2b$12$jSRYvuROwYQO9sjwrPLr5uLXMPjkm0DCUcNPzIVJtcNYF9RPuDv6e','zhaolang@herb.com','13800000006',1,'赵浪','2026-08-13 09:30:00','2026-08-13 09:30:00'),(7,'zhouxin','$2b$12$WRdYWRZ.uDDnXUANU26n7.Ljj/gqjJfDKWbShQQ4RpoXsJ9PgQZMS','zhouxin@herb.com','13800000007',1,'周欣','2026-08-14 10:00:00','2026-08-14 10:00:00'),(8,'fangmeng','$2b$12$KZVbsjo6K4bGGtGTE7engulzG7eC9KxIbAxcxKMXN0us2dyO7V23m','fangmeng@herb.com','13800000008',1,'方猛','2026-08-15 11:30:00','2026-08-15 11:30:00');
/*!40000 ALTER TABLE `sys_user` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_user_login_log`
--

DROP TABLE IF EXISTS `sys_user_login_log`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_user_login_log` (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `user_id` int NOT NULL COMMENT '用户id（逻辑外键->sys_user.id）',
  `username` varchar(255) NOT NULL COMMENT '登录账号（冗余，便于审计）',
  `login_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '登录时间',
  `ip` varchar(50) DEFAULT NULL COMMENT '登录IP',
  `user_agent` varchar(500) DEFAULT NULL COMMENT '客户端标识',
  `success` int NOT NULL DEFAULT '1' COMMENT '是否成功（0=失败,1=成功）',
  `fail_reason` varchar(100) DEFAULT NULL COMMENT '失败原因（如 密码错误/账号已停用）',
  PRIMARY KEY (`id`),
  KEY `idx_login_log_user_success_time` (`user_id`,`success`,`login_time`),
  KEY `idx_login_log_time` (`login_time`)
) ENGINE=InnoDB AUTO_INCREMENT=900035 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='用户登录日志表（无物理外键）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_user_login_log`
--

LOCK TABLES `sys_user_login_log` WRITE;
/*!40000 ALTER TABLE `sys_user_login_log` DISABLE KEYS */;
INSERT INTO `sys_user_login_log` VALUES (1,1,'admin','2026-11-21 08:30:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',1,NULL),(2,2,'zhangwei','2026-11-21 07:45:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',1,NULL),(3,3,'liyue','2026-11-21 09:05:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',1,NULL),(4,4,'wangfang','2026-11-20 18:20:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',1,NULL),(5,5,'chenming','2026-11-19 14:00:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',1,NULL),(6,5,'chenming','2026-11-21 09:12:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',0,'账号已停用'),(7,2,'zhangwei','2026-11-21 07:43:00','127.0.0.1','Mozilla/5.0 (Windows NT 10.0; Win64; x64)',0,'密码错误'),(8,1,'admin','2026-11-21 16:01:31',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(9,1,'admin','2026-11-21 16:01:42',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',0,'用户名或密码错误'),(10,1,'admin','2026-11-21 16:02:28',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(11,1,'admin','2026-11-21 16:07:08',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(12,1,'admin','2026-11-21 16:11:07',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(14,1,'admin','2026-11-21 16:11:32',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900002,1,'admin','2026-11-22 03:05:13',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900005,1,'admin','2026-11-22 03:05:37',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900008,3,'liyue','2026-11-22 03:54:35',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(900009,1,'admin','2026-11-22 04:00:12',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(900010,1,'admin','2026-11-22 04:34:47',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900011,1,'admin','2026-11-22 04:35:25',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900012,2,'zhangwei','2026-11-22 04:35:25',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900013,1,'admin','2026-11-22 04:35:48',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900014,1,'admin','2026-11-22 04:38:00',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900015,1,'admin','2026-11-22 04:38:27',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900016,2,'zhangwei','2026-11-22 04:38:27',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900017,1,'admin','2026-11-22 04:39:55',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900018,1,'admin','2026-11-22 04:41:25',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900019,1,'admin','2026-11-22 05:16:05',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900020,2,'zhangwei','2026-11-22 05:16:05',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900021,1,'admin','2026-11-22 05:16:25',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900022,1,'admin','2026-11-22 05:17:45',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900023,1,'admin','2026-11-22 05:17:53',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900024,1,'admin','2026-11-22 05:55:56',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900025,1,'admin','2026-11-22 05:55:57',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900026,1,'admin','2026-11-22 05:55:58',NULL,'Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26300; zh-CN) PowerShell/7.6.7',1,NULL),(900027,1,'admin','2026-11-22 05:59:53',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(900028,1,'admin','2026-11-22 06:00:17',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36 Edg/158.0.0.0',1,NULL),(900029,1,'admin','2026-11-22 06:00:40',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(900033,6,'zhaolang','2026-11-22 06:11:57',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL),(900034,1,'admin','2026-11-22 06:13:39',NULL,'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.147.0 Chrome/150.0.7871.250 Electron/43.8.9 Safari/537.36',1,NULL);
/*!40000 ALTER TABLE `sys_user_login_log` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_user_profile`
--

DROP TABLE IF EXISTS `sys_user_profile`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_user_profile` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `user_id` int NOT NULL COMMENT '用户id（逻辑外键->sys_user.id）',
  `store_id` int DEFAULT NULL COMMENT '所属门店id（逻辑外键->sys_store.id；NULL=未分配）',
  `avatar_url` varchar(500) DEFAULT NULL COMMENT '头像URL',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_user_profile_user` (`user_id`),
  KEY `idx_user_profile_store` (`store_id`)
) ENGINE=InnoDB AUTO_INCREMENT=9 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='用户扩展信息表（门店/头像等，SysUser 三表之外）';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_user_profile`
--

LOCK TABLES `sys_user_profile` WRITE;
/*!40000 ALTER TABLE `sys_user_profile` DISABLE KEYS */;
INSERT INTO `sys_user_profile` VALUES (1,1,1,'https://example.com/avatars/admin.png','2026-11-21 23:48:48','2026-11-21 23:48:48'),(2,2,2,NULL,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(3,3,4,NULL,'2026-11-21 23:48:48','2026-11-21 16:13:17'),(4,4,4,NULL,'2026-11-21 23:48:48','2026-11-21 23:48:48'),(5,5,5,NULL,'2026-11-21 23:48:48','2026-11-21 23:48:48');
/*!40000 ALTER TABLE `sys_user_profile` ENABLE KEYS */;
UNLOCK TABLES;

--
-- Table structure for table `sys_user_role`
--

DROP TABLE IF EXISTS `sys_user_role`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!50503 SET character_set_client = utf8mb4 */;
CREATE TABLE `sys_user_role` (
  `id` int NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `userId` int DEFAULT NULL COMMENT '用户id',
  `roleId` int DEFAULT NULL COMMENT '角色id',
  `create_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  `update_time` datetime DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_user_role` (`userId`,`roleId`)
) ENGINE=InnoDB AUTO_INCREMENT=15 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='用户角色表';
/*!40101 SET character_set_client = @saved_cs_client */;

--
-- Dumping data for table `sys_user_role`
--

LOCK TABLES `sys_user_role` WRITE;
/*!40000 ALTER TABLE `sys_user_role` DISABLE KEYS */;
INSERT INTO `sys_user_role` VALUES (1,1,1,'2026-10-19 20:16:10','2026-10-19 20:16:10'),(2,2,2,'2026-10-19 20:16:10','2026-10-19 20:16:10'),(4,4,2,'2026-10-19 20:16:10','2026-10-19 20:16:10'),(5,5,2,'2026-10-19 20:16:10','2026-10-19 20:16:10'),(9,3,3,'2026-11-21 16:13:17','2026-11-21 16:13:17'),(12,6,2,'2026-11-22 14:08:34','2026-11-22 14:08:34'),(13,7,2,'2026-11-22 14:08:34','2026-11-22 14:08:34'),(14,8,2,'2026-11-22 14:08:34','2026-11-22 14:08:34');
/*!40000 ALTER TABLE `sys_user_role` ENABLE KEYS */;
UNLOCK TABLES;
/*!40103 SET TIME_ZONE=@OLD_TIME_ZONE */;

/*!40101 SET SQL_MODE=@OLD_SQL_MODE */;
/*!40014 SET FOREIGN_KEY_CHECKS=@OLD_FOREIGN_KEY_CHECKS */;
/*!40014 SET UNIQUE_CHECKS=@OLD_UNIQUE_CHECKS */;
/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
/*!40111 SET SQL_NOTES=@OLD_SQL_NOTES */;

-- Dump completed on 2026-11-22 16:35:17
