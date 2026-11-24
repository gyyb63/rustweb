-- Active: 1795413340417@@127.0.0.1@3306@herb
-- ============================================================
-- herb 数据库：聊天室消息表（方案 B · 持久化）
--
-- 设计约定：
--   1. 采用"逻辑外键"（由应用程序层维护表间关系），不使用数据库 FOREIGN KEY 约束；
--   2. 表名与字段名与后端 Sea-ORM 实体模型保持一致；
--   3. create_time 为公共字段，默认 now()；
--   4. 字符集 utf8mb4，与全库一致；
--   5. 执行方式：
--      mysql -h 127.0.0.1 -u root -p371727 herb < sql/chat.sql
--      远程容器：sudo docker exec -i mysql-herb mysql -uroot -p371727 < chat.sql
--
-- 表间逻辑关联说明（无任何物理外键）：
--   - chat_messages.user_id        -> sys_user.id（发送者）
--   - chat_messages.session_id     -> sys_user_session.session_id（登录会话，便于审计）
--   - chat_messages.room           -> 应用内约定的频道名（如 default）
-- ============================================================
use herb;

-- ============================================================
-- 聊天消息表（聊天室消息持久化）
-- ============================================================
CREATE TABLE IF NOT EXISTS `chat_messages` (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键id',
  `session_id` varchar(64) NOT NULL COMMENT '会话ID（对应JWT的sid声明，逻辑外键->sys_user_session.session_id）',
  `room` varchar(32) NOT NULL DEFAULT 'default' COMMENT '房间/频道名（默认 default）',
  `user_id` int NOT NULL COMMENT '发送者用户id（逻辑外键->sys_user.id）',
  `username` varchar(255) NOT NULL COMMENT '发送者用户名（冗余，便于展示与审计）',
  `content` text NOT NULL COMMENT '消息内容',
  `create_time` datetime NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '发送时间',
  PRIMARY KEY (`id`),
  KEY `idx_chat_room_time` (`room`,`create_time`) COMMENT '按频道+时间查询历史消息',
  KEY `idx_chat_session` (`session_id`) COMMENT '按会话检索',
  KEY `idx_chat_user` (`user_id`) COMMENT '按用户检索'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci COMMENT='聊天消息表（无物理外键）';
