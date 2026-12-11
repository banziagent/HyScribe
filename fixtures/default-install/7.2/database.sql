/*M!999999\- enable the sandbox mode */ 

/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!40101 SET NAMES utf8mb4 */;
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40103 SET TIME_ZONE='+00:00' */;
/*!40014 SET @OLD_UNIQUE_CHECKS=@@UNIQUE_CHECKS, UNIQUE_CHECKS=0 */;
/*!40014 SET @OLD_FOREIGN_KEY_CHECKS=@@FOREIGN_KEY_CHECKS, FOREIGN_KEY_CHECKS=0 */;
/*!40101 SET @OLD_SQL_MODE=@@SQL_MODE, SQL_MODE='NO_AUTO_VALUE_ON_ZERO' */;
/*M!100616 SET @OLD_NOTE_VERBOSITY=@@NOTE_VERBOSITY, NOTE_VERBOSITY=0 */;
DROP TABLE IF EXISTS `wp_commentmeta`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_commentmeta` (
  `meta_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `comment_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `meta_key` varchar(255) DEFAULT NULL,
  `meta_value` longtext DEFAULT NULL,
  PRIMARY KEY (`meta_id`),
  KEY `comment_id` (`comment_id`),
  KEY `meta_key` (`meta_key`(191))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_commentmeta` WRITE;
/*!40000 ALTER TABLE `wp_commentmeta` DISABLE KEYS */;
/*!40000 ALTER TABLE `wp_commentmeta` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_comments`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_comments` (
  `comment_ID` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `comment_post_ID` bigint(20) unsigned NOT NULL DEFAULT 0,
  `comment_author` tinytext NOT NULL,
  `comment_author_email` varchar(100) NOT NULL DEFAULT '',
  `comment_author_url` varchar(200) NOT NULL DEFAULT '',
  `comment_author_IP` varchar(100) NOT NULL DEFAULT '',
  `comment_date` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `comment_date_gmt` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `comment_content` text NOT NULL,
  `comment_karma` int(11) NOT NULL DEFAULT 0,
  `comment_approved` varchar(20) NOT NULL DEFAULT '1',
  `comment_agent` varchar(255) NOT NULL DEFAULT '',
  `comment_type` varchar(20) NOT NULL DEFAULT 'comment',
  `comment_parent` bigint(20) unsigned NOT NULL DEFAULT 0,
  `user_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  PRIMARY KEY (`comment_ID`),
  KEY `comment_post_ID` (`comment_post_ID`),
  KEY `comment_approved_date_gmt` (`comment_approved`,`comment_date_gmt`),
  KEY `comment_date_gmt` (`comment_date_gmt`),
  KEY `comment_parent` (`comment_parent`),
  KEY `comment_author_email` (`comment_author_email`(10))
) ENGINE=InnoDB AUTO_INCREMENT=2 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_comments` WRITE;
/*!40000 ALTER TABLE `wp_comments` DISABLE KEYS */;
INSERT INTO `wp_comments` VALUES (1,1,'A WordPress Commenter','wapuu@wordpress.example','https://wordpress.org/','','2026-12-11 10:25:45','2026-12-11 10:25:45','Hi, this is a comment.\nTo get started with moderating, editing, and deleting comments, please visit the Comments screen in the dashboard.\nCommenter avatars come from <a href=\"https://gravatar.com/\">Gravatar</a>.',0,'1','','comment',0,0);
/*!40000 ALTER TABLE `wp_comments` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_links`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_links` (
  `link_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `link_url` varchar(255) NOT NULL DEFAULT '',
  `link_name` varchar(255) NOT NULL DEFAULT '',
  `link_image` varchar(255) NOT NULL DEFAULT '',
  `link_target` varchar(25) NOT NULL DEFAULT '',
  `link_description` varchar(255) NOT NULL DEFAULT '',
  `link_visible` varchar(20) NOT NULL DEFAULT 'Y',
  `link_owner` bigint(20) unsigned NOT NULL DEFAULT 1,
  `link_rating` int(11) NOT NULL DEFAULT 0,
  `link_updated` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `link_rel` varchar(255) NOT NULL DEFAULT '',
  `link_notes` mediumtext NOT NULL,
  `link_rss` varchar(255) NOT NULL DEFAULT '',
  PRIMARY KEY (`link_id`),
  KEY `link_visible` (`link_visible`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_links` WRITE;
/*!40000 ALTER TABLE `wp_links` DISABLE KEYS */;
/*!40000 ALTER TABLE `wp_links` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_options`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_options` (
  `option_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `option_name` varchar(191) NOT NULL DEFAULT '',
  `option_value` longtext NOT NULL,
  `autoload` varchar(20) NOT NULL DEFAULT 'yes',
  PRIMARY KEY (`option_id`),
  UNIQUE KEY `option_name` (`option_name`),
  KEY `autoload` (`autoload`)
) ENGINE=InnoDB AUTO_INCREMENT=127 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_options` WRITE;
/*!40000 ALTER TABLE `wp_options` DISABLE KEYS */;
INSERT INTO `wp_options` VALUES (1,'cron','a:6:{i:1796984745;a:3:{s:32:\"recovery_mode_clean_expired_keys\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:5:\"daily\";s:4:\"args\";a:0:{}s:8:\"interval\";i:86400;}}s:34:\"wp_privacy_delete_old_export_files\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:6:\"hourly\";s:4:\"args\";a:0:{}s:8:\"interval\";i:3600;}}s:41:\"wp_privacy_personal_data_cleanup_requests\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:5:\"daily\";s:4:\"args\";a:0:{}s:8:\"interval\";i:86400;}}}i:1796988345;a:1:{s:16:\"wp_version_check\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:10:\"twicedaily\";s:4:\"args\";a:0:{}s:8:\"interval\";i:43200;}}}i:1796990145;a:1:{s:17:\"wp_update_plugins\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:10:\"twicedaily\";s:4:\"args\";a:0:{}s:8:\"interval\";i:43200;}}}i:1796991945;a:1:{s:16:\"wp_update_themes\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:10:\"twicedaily\";s:4:\"args\";a:0:{}s:8:\"interval\";i:43200;}}}i:1797071145;a:1:{s:30:\"wp_site_health_scheduled_check\";a:1:{s:32:\"40cd750bba9870f18aada2478b24840a\";a:3:{s:8:\"schedule\";s:6:\"weekly\";s:4:\"args\";a:0:{}s:8:\"interval\";i:604800;}}}s:7:\"version\";i:2;}','on');
INSERT INTO `wp_options` VALUES (2,'siteurl','http://default-install.test','on');
INSERT INTO `wp_options` VALUES (3,'home','http://default-install.test','on');
INSERT INTO `wp_options` VALUES (4,'blogname','HyScribe Default Install','on');
INSERT INTO `wp_options` VALUES (5,'blogdescription','','on');
INSERT INTO `wp_options` VALUES (6,'users_can_register','0','on');
INSERT INTO `wp_options` VALUES (7,'admin_email','admin@default-install.test','on');
INSERT INTO `wp_options` VALUES (8,'start_of_week','1','on');
INSERT INTO `wp_options` VALUES (9,'use_balanceTags','0','on');
INSERT INTO `wp_options` VALUES (10,'use_smilies','1','on');
INSERT INTO `wp_options` VALUES (11,'require_name_email','1','on');
INSERT INTO `wp_options` VALUES (12,'comments_notify','1','on');
INSERT INTO `wp_options` VALUES (13,'posts_per_rss','10','on');
INSERT INTO `wp_options` VALUES (14,'rss_use_excerpt','0','on');
INSERT INTO `wp_options` VALUES (15,'mailserver_url','mail.example.com','on');
INSERT INTO `wp_options` VALUES (16,'mailserver_login','login@example.com','on');
INSERT INTO `wp_options` VALUES (17,'mailserver_pass','','on');
INSERT INTO `wp_options` VALUES (18,'mailserver_port','110','on');
INSERT INTO `wp_options` VALUES (19,'default_category','1','on');
INSERT INTO `wp_options` VALUES (20,'default_comment_status','open','on');
INSERT INTO `wp_options` VALUES (21,'default_ping_status','open','on');
INSERT INTO `wp_options` VALUES (22,'default_pingback_flag','1','on');
INSERT INTO `wp_options` VALUES (23,'posts_per_page','10','on');
INSERT INTO `wp_options` VALUES (24,'date_format','F j, Y','on');
INSERT INTO `wp_options` VALUES (25,'time_format','g:i a','on');
INSERT INTO `wp_options` VALUES (26,'links_updated_date_format','F j, Y g:i a','on');
INSERT INTO `wp_options` VALUES (27,'comment_moderation','0','on');
INSERT INTO `wp_options` VALUES (28,'moderation_notify','1','on');
INSERT INTO `wp_options` VALUES (29,'permalink_structure','','on');
INSERT INTO `wp_options` VALUES (30,'rewrite_rules','','on');
INSERT INTO `wp_options` VALUES (31,'hack_file','0','on');
INSERT INTO `wp_options` VALUES (32,'blog_charset','UTF-8','on');
INSERT INTO `wp_options` VALUES (33,'moderation_keys','','off');
INSERT INTO `wp_options` VALUES (34,'active_plugins','a:0:{}','on');
INSERT INTO `wp_options` VALUES (35,'category_base','','on');
INSERT INTO `wp_options` VALUES (36,'ping_sites','https://rpc.pingomatic.com/','on');
INSERT INTO `wp_options` VALUES (37,'comment_max_links','2','on');
INSERT INTO `wp_options` VALUES (38,'gmt_offset','0','on');
INSERT INTO `wp_options` VALUES (39,'default_email_category','1','on');
INSERT INTO `wp_options` VALUES (40,'recently_edited','','off');
INSERT INTO `wp_options` VALUES (41,'template','ipsum','on');
INSERT INTO `wp_options` VALUES (42,'stylesheet','ipsum','on');
INSERT INTO `wp_options` VALUES (43,'comment_registration','0','on');
INSERT INTO `wp_options` VALUES (44,'html_type','text/html','on');
INSERT INTO `wp_options` VALUES (45,'use_trackback','0','on');
INSERT INTO `wp_options` VALUES (46,'default_role','subscriber','on');
INSERT INTO `wp_options` VALUES (47,'db_version','64486','on');
INSERT INTO `wp_options` VALUES (48,'uploads_use_yearmonth_folders','1','on');
INSERT INTO `wp_options` VALUES (49,'upload_path','','on');
INSERT INTO `wp_options` VALUES (50,'blog_public','1','on');
INSERT INTO `wp_options` VALUES (51,'default_link_category','2','on');
INSERT INTO `wp_options` VALUES (52,'show_on_front','posts','on');
INSERT INTO `wp_options` VALUES (53,'tag_base','','on');
INSERT INTO `wp_options` VALUES (54,'show_avatars','1','on');
INSERT INTO `wp_options` VALUES (55,'avatar_rating','G','on');
INSERT INTO `wp_options` VALUES (56,'upload_url_path','','on');
INSERT INTO `wp_options` VALUES (57,'thumbnail_size_w','150','on');
INSERT INTO `wp_options` VALUES (58,'thumbnail_size_h','150','on');
INSERT INTO `wp_options` VALUES (59,'thumbnail_crop','1','on');
INSERT INTO `wp_options` VALUES (60,'medium_size_w','300','on');
INSERT INTO `wp_options` VALUES (61,'medium_size_h','300','on');
INSERT INTO `wp_options` VALUES (62,'avatar_default','mystery','on');
INSERT INTO `wp_options` VALUES (63,'large_size_w','1024','on');
INSERT INTO `wp_options` VALUES (64,'large_size_h','1024','on');
INSERT INTO `wp_options` VALUES (65,'image_default_link_type','none','on');
INSERT INTO `wp_options` VALUES (66,'image_default_size','','on');
INSERT INTO `wp_options` VALUES (67,'image_default_align','','on');
INSERT INTO `wp_options` VALUES (68,'close_comments_for_old_posts','0','on');
INSERT INTO `wp_options` VALUES (69,'close_comments_days_old','14','on');
INSERT INTO `wp_options` VALUES (70,'thread_comments','1','on');
INSERT INTO `wp_options` VALUES (71,'thread_comments_depth','5','on');
INSERT INTO `wp_options` VALUES (72,'page_comments','0','on');
INSERT INTO `wp_options` VALUES (73,'comments_per_page','50','on');
INSERT INTO `wp_options` VALUES (74,'default_comments_page','newest','on');
INSERT INTO `wp_options` VALUES (75,'comment_order','asc','on');
INSERT INTO `wp_options` VALUES (76,'sticky_posts','a:0:{}','on');
INSERT INTO `wp_options` VALUES (77,'widget_categories','a:0:{}','on');
INSERT INTO `wp_options` VALUES (78,'widget_text','a:0:{}','on');
INSERT INTO `wp_options` VALUES (79,'widget_rss','a:0:{}','on');
INSERT INTO `wp_options` VALUES (80,'uninstall_plugins','a:0:{}','off');
INSERT INTO `wp_options` VALUES (81,'timezone_string','','on');
INSERT INTO `wp_options` VALUES (82,'page_for_posts','0','on');
INSERT INTO `wp_options` VALUES (83,'page_on_front','0','on');
INSERT INTO `wp_options` VALUES (84,'default_post_format','0','on');
INSERT INTO `wp_options` VALUES (85,'link_manager_enabled','0','on');
INSERT INTO `wp_options` VALUES (86,'finished_splitting_shared_terms','1','on');
INSERT INTO `wp_options` VALUES (87,'site_icon','0','on');
INSERT INTO `wp_options` VALUES (88,'medium_large_size_w','768','on');
INSERT INTO `wp_options` VALUES (89,'medium_large_size_h','0','on');
INSERT INTO `wp_options` VALUES (90,'wp_page_for_privacy_policy','3','on');
INSERT INTO `wp_options` VALUES (91,'show_comments_cookies_opt_in','1','on');
INSERT INTO `wp_options` VALUES (92,'admin_email_lifespan','1812536745','on');
INSERT INTO `wp_options` VALUES (93,'disallowed_keys','','off');
INSERT INTO `wp_options` VALUES (94,'comment_previously_approved','1','on');
INSERT INTO `wp_options` VALUES (95,'auto_plugin_theme_update_emails','a:0:{}','off');
INSERT INTO `wp_options` VALUES (96,'auto_update_core_dev','enabled','on');
INSERT INTO `wp_options` VALUES (97,'auto_update_core_minor','enabled','on');
INSERT INTO `wp_options` VALUES (98,'auto_update_core_major','enabled','on');
INSERT INTO `wp_options` VALUES (99,'wp_force_deactivated_plugins','a:0:{}','on');
INSERT INTO `wp_options` VALUES (100,'wp_attachment_pages_enabled','0','on');
INSERT INTO `wp_options` VALUES (101,'wp_notes_notify','1','on');
INSERT INTO `wp_options` VALUES (102,'wp_random_base','','on');
INSERT INTO `wp_options` VALUES (103,'initial_db_version','64486','on');
INSERT INTO `wp_options` VALUES (104,'wp_user_roles','a:5:{s:13:\"administrator\";a:2:{s:4:\"name\";s:13:\"Administrator\";s:12:\"capabilities\";a:61:{s:13:\"switch_themes\";b:1;s:11:\"edit_themes\";b:1;s:16:\"activate_plugins\";b:1;s:12:\"edit_plugins\";b:1;s:10:\"edit_users\";b:1;s:10:\"edit_files\";b:1;s:14:\"manage_options\";b:1;s:17:\"moderate_comments\";b:1;s:17:\"manage_categories\";b:1;s:12:\"manage_links\";b:1;s:12:\"upload_files\";b:1;s:6:\"import\";b:1;s:15:\"unfiltered_html\";b:1;s:10:\"edit_posts\";b:1;s:17:\"edit_others_posts\";b:1;s:20:\"edit_published_posts\";b:1;s:13:\"publish_posts\";b:1;s:10:\"edit_pages\";b:1;s:4:\"read\";b:1;s:8:\"level_10\";b:1;s:7:\"level_9\";b:1;s:7:\"level_8\";b:1;s:7:\"level_7\";b:1;s:7:\"level_6\";b:1;s:7:\"level_5\";b:1;s:7:\"level_4\";b:1;s:7:\"level_3\";b:1;s:7:\"level_2\";b:1;s:7:\"level_1\";b:1;s:7:\"level_0\";b:1;s:17:\"edit_others_pages\";b:1;s:20:\"edit_published_pages\";b:1;s:13:\"publish_pages\";b:1;s:12:\"delete_pages\";b:1;s:19:\"delete_others_pages\";b:1;s:22:\"delete_published_pages\";b:1;s:12:\"delete_posts\";b:1;s:19:\"delete_others_posts\";b:1;s:22:\"delete_published_posts\";b:1;s:20:\"delete_private_posts\";b:1;s:18:\"edit_private_posts\";b:1;s:18:\"read_private_posts\";b:1;s:20:\"delete_private_pages\";b:1;s:18:\"edit_private_pages\";b:1;s:18:\"read_private_pages\";b:1;s:12:\"delete_users\";b:1;s:12:\"create_users\";b:1;s:17:\"unfiltered_upload\";b:1;s:14:\"edit_dashboard\";b:1;s:14:\"update_plugins\";b:1;s:14:\"delete_plugins\";b:1;s:15:\"install_plugins\";b:1;s:13:\"update_themes\";b:1;s:14:\"install_themes\";b:1;s:11:\"update_core\";b:1;s:10:\"list_users\";b:1;s:12:\"remove_users\";b:1;s:13:\"promote_users\";b:1;s:18:\"edit_theme_options\";b:1;s:13:\"delete_themes\";b:1;s:6:\"export\";b:1;}}s:6:\"editor\";a:2:{s:4:\"name\";s:6:\"Editor\";s:12:\"capabilities\";a:34:{s:17:\"moderate_comments\";b:1;s:17:\"manage_categories\";b:1;s:12:\"manage_links\";b:1;s:12:\"upload_files\";b:1;s:15:\"unfiltered_html\";b:1;s:10:\"edit_posts\";b:1;s:17:\"edit_others_posts\";b:1;s:20:\"edit_published_posts\";b:1;s:13:\"publish_posts\";b:1;s:10:\"edit_pages\";b:1;s:4:\"read\";b:1;s:7:\"level_7\";b:1;s:7:\"level_6\";b:1;s:7:\"level_5\";b:1;s:7:\"level_4\";b:1;s:7:\"level_3\";b:1;s:7:\"level_2\";b:1;s:7:\"level_1\";b:1;s:7:\"level_0\";b:1;s:17:\"edit_others_pages\";b:1;s:20:\"edit_published_pages\";b:1;s:13:\"publish_pages\";b:1;s:12:\"delete_pages\";b:1;s:19:\"delete_others_pages\";b:1;s:22:\"delete_published_pages\";b:1;s:12:\"delete_posts\";b:1;s:19:\"delete_others_posts\";b:1;s:22:\"delete_published_posts\";b:1;s:20:\"delete_private_posts\";b:1;s:18:\"edit_private_posts\";b:1;s:18:\"read_private_posts\";b:1;s:20:\"delete_private_pages\";b:1;s:18:\"edit_private_pages\";b:1;s:18:\"read_private_pages\";b:1;}}s:6:\"author\";a:2:{s:4:\"name\";s:6:\"Author\";s:12:\"capabilities\";a:10:{s:12:\"upload_files\";b:1;s:10:\"edit_posts\";b:1;s:20:\"edit_published_posts\";b:1;s:13:\"publish_posts\";b:1;s:4:\"read\";b:1;s:7:\"level_2\";b:1;s:7:\"level_1\";b:1;s:7:\"level_0\";b:1;s:12:\"delete_posts\";b:1;s:22:\"delete_published_posts\";b:1;}}s:11:\"contributor\";a:2:{s:4:\"name\";s:11:\"Contributor\";s:12:\"capabilities\";a:5:{s:10:\"edit_posts\";b:1;s:4:\"read\";b:1;s:7:\"level_1\";b:1;s:7:\"level_0\";b:1;s:12:\"delete_posts\";b:1;}}s:10:\"subscriber\";a:2:{s:4:\"name\";s:10:\"Subscriber\";s:12:\"capabilities\";a:2:{s:4:\"read\";b:1;s:7:\"level_0\";b:1;}}}','on');
INSERT INTO `wp_options` VALUES (105,'fresh_site','1','off');
INSERT INTO `wp_options` VALUES (106,'user_count','1','off');
INSERT INTO `wp_options` VALUES (107,'widget_block','a:6:{i:2;a:1:{s:7:\"content\";s:19:\"<!-- wp:search /-->\";}i:3;a:1:{s:7:\"content\";s:154:\"<!-- wp:group --><div class=\"wp-block-group\"><!-- wp:heading --><h2>Recent Posts</h2><!-- /wp:heading --><!-- wp:latest-posts /--></div><!-- /wp:group -->\";}i:4;a:1:{s:7:\"content\";s:227:\"<!-- wp:group --><div class=\"wp-block-group\"><!-- wp:heading --><h2>Recent Comments</h2><!-- /wp:heading --><!-- wp:latest-comments {\"displayAvatar\":false,\"displayDate\":false,\"displayExcerpt\":false} /--></div><!-- /wp:group -->\";}i:5;a:1:{s:7:\"content\";s:146:\"<!-- wp:group --><div class=\"wp-block-group\"><!-- wp:heading --><h2>Archives</h2><!-- /wp:heading --><!-- wp:archives /--></div><!-- /wp:group -->\";}i:6;a:1:{s:7:\"content\";s:150:\"<!-- wp:group --><div class=\"wp-block-group\"><!-- wp:heading --><h2>Categories</h2><!-- /wp:heading --><!-- wp:categories /--></div><!-- /wp:group -->\";}s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (108,'sidebars_widgets','a:4:{s:19:\"wp_inactive_widgets\";a:0:{}s:9:\"sidebar-1\";a:3:{i:0;s:7:\"block-2\";i:1;s:7:\"block-3\";i:2;s:7:\"block-4\";}s:9:\"sidebar-2\";a:2:{i:0;s:7:\"block-5\";i:1;s:7:\"block-6\";}s:13:\"array_version\";i:3;}','auto');
INSERT INTO `wp_options` VALUES (109,'widget_pages','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (110,'widget_calendar','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (111,'widget_archives','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (112,'widget_media_audio','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (113,'widget_media_image','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (114,'widget_media_gallery','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (115,'widget_media_video','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (116,'widget_meta','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (117,'widget_search','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (118,'widget_recent-posts','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (119,'widget_recent-comments','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (120,'widget_tag_cloud','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (121,'widget_nav_menu','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (122,'widget_custom_html','a:1:{s:12:\"_multiwidget\";i:1;}','auto');
INSERT INTO `wp_options` VALUES (123,'_transient_wp_core_block_css_files','a:2:{s:7:\"version\";s:3:\"7.2\";s:5:\"files\";a:636:{i:0;s:31:\"accordion-heading/style-rtl.css\";i:1;s:35:\"accordion-heading/style-rtl.min.css\";i:2;s:27:\"accordion-heading/style.css\";i:3;s:31:\"accordion-heading/style.min.css\";i:4;s:28:\"accordion-item/style-rtl.css\";i:5;s:32:\"accordion-item/style-rtl.min.css\";i:6;s:24:\"accordion-item/style.css\";i:7;s:28:\"accordion-item/style.min.css\";i:8;s:29:\"accordion-panel/style-rtl.css\";i:9;s:33:\"accordion-panel/style-rtl.min.css\";i:10;s:25:\"accordion-panel/style.css\";i:11;s:29:\"accordion-panel/style.min.css\";i:12;s:23:\"accordion/style-rtl.css\";i:13;s:27:\"accordion/style-rtl.min.css\";i:14;s:19:\"accordion/style.css\";i:15;s:23:\"accordion/style.min.css\";i:16;s:22:\"archives/style-rtl.css\";i:17;s:26:\"archives/style-rtl.min.css\";i:18;s:18:\"archives/style.css\";i:19;s:22:\"archives/style.min.css\";i:20;s:20:\"audio/editor-rtl.css\";i:21;s:24:\"audio/editor-rtl.min.css\";i:22;s:16:\"audio/editor.css\";i:23;s:20:\"audio/editor.min.css\";i:24;s:19:\"audio/style-rtl.css\";i:25;s:23:\"audio/style-rtl.min.css\";i:26;s:15:\"audio/style.css\";i:27;s:19:\"audio/style.min.css\";i:28;s:19:\"audio/theme-rtl.css\";i:29;s:23:\"audio/theme-rtl.min.css\";i:30;s:15:\"audio/theme.css\";i:31;s:19:\"audio/theme.min.css\";i:32;s:21:\"avatar/editor-rtl.css\";i:33;s:25:\"avatar/editor-rtl.min.css\";i:34;s:17:\"avatar/editor.css\";i:35;s:21:\"avatar/editor.min.css\";i:36;s:20:\"avatar/style-rtl.css\";i:37;s:24:\"avatar/style-rtl.min.css\";i:38;s:16:\"avatar/style.css\";i:39;s:20:\"avatar/style.min.css\";i:40;s:25:\"breadcrumbs/style-rtl.css\";i:41;s:29:\"breadcrumbs/style-rtl.min.css\";i:42;s:21:\"breadcrumbs/style.css\";i:43;s:25:\"breadcrumbs/style.min.css\";i:44;s:21:\"button/editor-rtl.css\";i:45;s:25:\"button/editor-rtl.min.css\";i:46;s:17:\"button/editor.css\";i:47;s:21:\"button/editor.min.css\";i:48;s:20:\"button/style-rtl.css\";i:49;s:24:\"button/style-rtl.min.css\";i:50;s:16:\"button/style.css\";i:51;s:20:\"button/style.min.css\";i:52;s:22:\"buttons/editor-rtl.css\";i:53;s:26:\"buttons/editor-rtl.min.css\";i:54;s:18:\"buttons/editor.css\";i:55;s:22:\"buttons/editor.min.css\";i:56;s:21:\"buttons/style-rtl.css\";i:57;s:25:\"buttons/style-rtl.min.css\";i:58;s:17:\"buttons/style.css\";i:59;s:21:\"buttons/style.min.css\";i:60;s:22:\"calendar/style-rtl.css\";i:61;s:26:\"calendar/style-rtl.min.css\";i:62;s:18:\"calendar/style.css\";i:63;s:22:\"calendar/style.min.css\";i:64;s:25:\"categories/editor-rtl.css\";i:65;s:29:\"categories/editor-rtl.min.css\";i:66;s:21:\"categories/editor.css\";i:67;s:25:\"categories/editor.min.css\";i:68;s:24:\"categories/style-rtl.css\";i:69;s:28:\"categories/style-rtl.min.css\";i:70;s:20:\"categories/style.css\";i:71;s:24:\"categories/style.min.css\";i:72;s:19:\"code/editor-rtl.css\";i:73;s:23:\"code/editor-rtl.min.css\";i:74;s:15:\"code/editor.css\";i:75;s:19:\"code/editor.min.css\";i:76;s:18:\"code/style-rtl.css\";i:77;s:22:\"code/style-rtl.min.css\";i:78;s:14:\"code/style.css\";i:79;s:18:\"code/style.min.css\";i:80;s:18:\"code/theme-rtl.css\";i:81;s:22:\"code/theme-rtl.min.css\";i:82;s:14:\"code/theme.css\";i:83;s:18:\"code/theme.min.css\";i:84;s:22:\"columns/editor-rtl.css\";i:85;s:26:\"columns/editor-rtl.min.css\";i:86;s:18:\"columns/editor.css\";i:87;s:22:\"columns/editor.min.css\";i:88;s:21:\"columns/style-rtl.css\";i:89;s:25:\"columns/style-rtl.min.css\";i:90;s:17:\"columns/style.css\";i:91;s:21:\"columns/style.min.css\";i:92;s:33:\"comment-author-name/style-rtl.css\";i:93;s:37:\"comment-author-name/style-rtl.min.css\";i:94;s:29:\"comment-author-name/style.css\";i:95;s:33:\"comment-author-name/style.min.css\";i:96;s:29:\"comment-content/style-rtl.css\";i:97;s:33:\"comment-content/style-rtl.min.css\";i:98;s:25:\"comment-content/style.css\";i:99;s:29:\"comment-content/style.min.css\";i:100;s:26:\"comment-date/style-rtl.css\";i:101;s:30:\"comment-date/style-rtl.min.css\";i:102;s:22:\"comment-date/style.css\";i:103;s:26:\"comment-date/style.min.css\";i:104;s:31:\"comment-edit-link/style-rtl.css\";i:105;s:35:\"comment-edit-link/style-rtl.min.css\";i:106;s:27:\"comment-edit-link/style.css\";i:107;s:31:\"comment-edit-link/style.min.css\";i:108;s:32:\"comment-reply-link/style-rtl.css\";i:109;s:36:\"comment-reply-link/style-rtl.min.css\";i:110;s:28:\"comment-reply-link/style.css\";i:111;s:32:\"comment-reply-link/style.min.css\";i:112;s:30:\"comment-template/style-rtl.css\";i:113;s:34:\"comment-template/style-rtl.min.css\";i:114;s:26:\"comment-template/style.css\";i:115;s:30:\"comment-template/style.min.css\";i:116;s:38:\"comments-pagination-next/style-rtl.css\";i:117;s:42:\"comments-pagination-next/style-rtl.min.css\";i:118;s:34:\"comments-pagination-next/style.css\";i:119;s:38:\"comments-pagination-next/style.min.css\";i:120;s:42:\"comments-pagination-numbers/editor-rtl.css\";i:121;s:46:\"comments-pagination-numbers/editor-rtl.min.css\";i:122;s:38:\"comments-pagination-numbers/editor.css\";i:123;s:42:\"comments-pagination-numbers/editor.min.css\";i:124;s:42:\"comments-pagination-previous/style-rtl.css\";i:125;s:46:\"comments-pagination-previous/style-rtl.min.css\";i:126;s:38:\"comments-pagination-previous/style.css\";i:127;s:42:\"comments-pagination-previous/style.min.css\";i:128;s:34:\"comments-pagination/editor-rtl.css\";i:129;s:38:\"comments-pagination/editor-rtl.min.css\";i:130;s:30:\"comments-pagination/editor.css\";i:131;s:34:\"comments-pagination/editor.min.css\";i:132;s:33:\"comments-pagination/style-rtl.css\";i:133;s:37:\"comments-pagination/style-rtl.min.css\";i:134;s:29:\"comments-pagination/style.css\";i:135;s:33:\"comments-pagination/style.min.css\";i:136;s:29:\"comments-title/editor-rtl.css\";i:137;s:33:\"comments-title/editor-rtl.min.css\";i:138;s:25:\"comments-title/editor.css\";i:139;s:29:\"comments-title/editor.min.css\";i:140;s:23:\"comments/editor-rtl.css\";i:141;s:27:\"comments/editor-rtl.min.css\";i:142;s:19:\"comments/editor.css\";i:143;s:23:\"comments/editor.min.css\";i:144;s:22:\"comments/style-rtl.css\";i:145;s:26:\"comments/style-rtl.min.css\";i:146;s:18:\"comments/style.css\";i:147;s:22:\"comments/style.min.css\";i:148;s:20:\"cover/editor-rtl.css\";i:149;s:24:\"cover/editor-rtl.min.css\";i:150;s:16:\"cover/editor.css\";i:151;s:20:\"cover/editor.min.css\";i:152;s:19:\"cover/style-rtl.css\";i:153;s:23:\"cover/style-rtl.min.css\";i:154;s:15:\"cover/style.css\";i:155;s:19:\"cover/style.min.css\";i:156;s:22:\"details/editor-rtl.css\";i:157;s:26:\"details/editor-rtl.min.css\";i:158;s:18:\"details/editor.css\";i:159;s:22:\"details/editor.min.css\";i:160;s:21:\"details/style-rtl.css\";i:161;s:25:\"details/style-rtl.min.css\";i:162;s:17:\"details/style.css\";i:163;s:21:\"details/style.min.css\";i:164;s:20:\"embed/editor-rtl.css\";i:165;s:24:\"embed/editor-rtl.min.css\";i:166;s:16:\"embed/editor.css\";i:167;s:20:\"embed/editor.min.css\";i:168;s:19:\"embed/style-rtl.css\";i:169;s:23:\"embed/style-rtl.min.css\";i:170;s:15:\"embed/style.css\";i:171;s:19:\"embed/style.min.css\";i:172;s:19:\"embed/theme-rtl.css\";i:173;s:23:\"embed/theme-rtl.min.css\";i:174;s:15:\"embed/theme.css\";i:175;s:19:\"embed/theme.min.css\";i:176;s:19:\"file/editor-rtl.css\";i:177;s:23:\"file/editor-rtl.min.css\";i:178;s:15:\"file/editor.css\";i:179;s:19:\"file/editor.min.css\";i:180;s:18:\"file/style-rtl.css\";i:181;s:22:\"file/style-rtl.min.css\";i:182;s:14:\"file/style.css\";i:183;s:18:\"file/style.min.css\";i:184;s:23:\"footnotes/style-rtl.css\";i:185;s:27:\"footnotes/style-rtl.min.css\";i:186;s:19:\"footnotes/style.css\";i:187;s:23:\"footnotes/style.min.css\";i:188;s:23:\"freeform/editor-rtl.css\";i:189;s:27:\"freeform/editor-rtl.min.css\";i:190;s:19:\"freeform/editor.css\";i:191;s:23:\"freeform/editor.min.css\";i:192;s:22:\"gallery/editor-rtl.css\";i:193;s:26:\"gallery/editor-rtl.min.css\";i:194;s:18:\"gallery/editor.css\";i:195;s:22:\"gallery/editor.min.css\";i:196;s:21:\"gallery/style-rtl.css\";i:197;s:25:\"gallery/style-rtl.min.css\";i:198;s:17:\"gallery/style.css\";i:199;s:21:\"gallery/style.min.css\";i:200;s:21:\"gallery/theme-rtl.css\";i:201;s:25:\"gallery/theme-rtl.min.css\";i:202;s:17:\"gallery/theme.css\";i:203;s:21:\"gallery/theme.min.css\";i:204;s:20:\"group/editor-rtl.css\";i:205;s:24:\"group/editor-rtl.min.css\";i:206;s:16:\"group/editor.css\";i:207;s:20:\"group/editor.min.css\";i:208;s:19:\"group/style-rtl.css\";i:209;s:23:\"group/style-rtl.min.css\";i:210;s:15:\"group/style.css\";i:211;s:19:\"group/style.min.css\";i:212;s:19:\"group/theme-rtl.css\";i:213;s:23:\"group/theme-rtl.min.css\";i:214;s:15:\"group/theme.css\";i:215;s:19:\"group/theme.min.css\";i:216;s:21:\"heading/style-rtl.css\";i:217;s:25:\"heading/style-rtl.min.css\";i:218;s:17:\"heading/style.css\";i:219;s:21:\"heading/style.min.css\";i:220;s:19:\"html/editor-rtl.css\";i:221;s:23:\"html/editor-rtl.min.css\";i:222;s:15:\"html/editor.css\";i:223;s:19:\"html/editor.min.css\";i:224;s:19:\"icon/editor-rtl.css\";i:225;s:23:\"icon/editor-rtl.min.css\";i:226;s:15:\"icon/editor.css\";i:227;s:19:\"icon/editor.min.css\";i:228;s:18:\"icon/style-rtl.css\";i:229;s:22:\"icon/style-rtl.min.css\";i:230;s:14:\"icon/style.css\";i:231;s:18:\"icon/style.min.css\";i:232;s:20:\"image/editor-rtl.css\";i:233;s:24:\"image/editor-rtl.min.css\";i:234;s:16:\"image/editor.css\";i:235;s:20:\"image/editor.min.css\";i:236;s:19:\"image/style-rtl.css\";i:237;s:23:\"image/style-rtl.min.css\";i:238;s:15:\"image/style.css\";i:239;s:19:\"image/style.min.css\";i:240;s:19:\"image/theme-rtl.css\";i:241;s:23:\"image/theme-rtl.min.css\";i:242;s:15:\"image/theme.css\";i:243;s:19:\"image/theme.min.css\";i:244;s:29:\"latest-comments/style-rtl.css\";i:245;s:33:\"latest-comments/style-rtl.min.css\";i:246;s:25:\"latest-comments/style.css\";i:247;s:29:\"latest-comments/style.min.css\";i:248;s:27:\"latest-posts/editor-rtl.css\";i:249;s:31:\"latest-posts/editor-rtl.min.css\";i:250;s:23:\"latest-posts/editor.css\";i:251;s:27:\"latest-posts/editor.min.css\";i:252;s:26:\"latest-posts/style-rtl.css\";i:253;s:30:\"latest-posts/style-rtl.min.css\";i:254;s:22:\"latest-posts/style.css\";i:255;s:26:\"latest-posts/style.min.css\";i:256;s:18:\"list/style-rtl.css\";i:257;s:22:\"list/style-rtl.min.css\";i:258;s:14:\"list/style.css\";i:259;s:18:\"list/style.min.css\";i:260;s:22:\"loginout/style-rtl.css\";i:261;s:26:\"loginout/style-rtl.min.css\";i:262;s:18:\"loginout/style.css\";i:263;s:22:\"loginout/style.min.css\";i:264;s:19:\"math/editor-rtl.css\";i:265;s:23:\"math/editor-rtl.min.css\";i:266;s:15:\"math/editor.css\";i:267;s:19:\"math/editor.min.css\";i:268;s:18:\"math/style-rtl.css\";i:269;s:22:\"math/style-rtl.min.css\";i:270;s:14:\"math/style.css\";i:271;s:18:\"math/style.min.css\";i:272;s:25:\"media-text/editor-rtl.css\";i:273;s:29:\"media-text/editor-rtl.min.css\";i:274;s:21:\"media-text/editor.css\";i:275;s:25:\"media-text/editor.min.css\";i:276;s:24:\"media-text/style-rtl.css\";i:277;s:28:\"media-text/style-rtl.min.css\";i:278;s:20:\"media-text/style.css\";i:279;s:24:\"media-text/style.min.css\";i:280;s:19:\"more/editor-rtl.css\";i:281;s:23:\"more/editor-rtl.min.css\";i:282;s:15:\"more/editor.css\";i:283;s:19:\"more/editor.min.css\";i:284;s:30:\"navigation-link/editor-rtl.css\";i:285;s:34:\"navigation-link/editor-rtl.min.css\";i:286;s:26:\"navigation-link/editor.css\";i:287;s:30:\"navigation-link/editor.min.css\";i:288;s:29:\"navigation-link/style-rtl.css\";i:289;s:33:\"navigation-link/style-rtl.min.css\";i:290;s:25:\"navigation-link/style.css\";i:291;s:29:\"navigation-link/style.min.css\";i:292;s:38:\"navigation-overlay-close/style-rtl.css\";i:293;s:42:\"navigation-overlay-close/style-rtl.min.css\";i:294;s:34:\"navigation-overlay-close/style.css\";i:295;s:38:\"navigation-overlay-close/style.min.css\";i:296;s:33:\"navigation-submenu/editor-rtl.css\";i:297;s:37:\"navigation-submenu/editor-rtl.min.css\";i:298;s:29:\"navigation-submenu/editor.css\";i:299;s:33:\"navigation-submenu/editor.min.css\";i:300;s:25:\"navigation/editor-rtl.css\";i:301;s:29:\"navigation/editor-rtl.min.css\";i:302;s:21:\"navigation/editor.css\";i:303;s:25:\"navigation/editor.min.css\";i:304;s:24:\"navigation/style-rtl.css\";i:305;s:28:\"navigation/style-rtl.min.css\";i:306;s:20:\"navigation/style.css\";i:307;s:24:\"navigation/style.min.css\";i:308;s:23:\"nextpage/editor-rtl.css\";i:309;s:27:\"nextpage/editor-rtl.min.css\";i:310;s:19:\"nextpage/editor.css\";i:311;s:23:\"nextpage/editor.min.css\";i:312;s:24:\"page-list/editor-rtl.css\";i:313;s:28:\"page-list/editor-rtl.min.css\";i:314;s:20:\"page-list/editor.css\";i:315;s:24:\"page-list/editor.min.css\";i:316;s:23:\"page-list/style-rtl.css\";i:317;s:27:\"page-list/style-rtl.min.css\";i:318;s:19:\"page-list/style.css\";i:319;s:23:\"page-list/style.min.css\";i:320;s:24:\"paragraph/editor-rtl.css\";i:321;s:28:\"paragraph/editor-rtl.min.css\";i:322;s:20:\"paragraph/editor.css\";i:323;s:24:\"paragraph/editor.min.css\";i:324;s:23:\"paragraph/style-rtl.css\";i:325;s:27:\"paragraph/style-rtl.min.css\";i:326;s:19:\"paragraph/style.css\";i:327;s:23:\"paragraph/style.min.css\";i:328;s:28:\"playlist-track/style-rtl.css\";i:329;s:32:\"playlist-track/style-rtl.min.css\";i:330;s:24:\"playlist-track/style.css\";i:331;s:28:\"playlist-track/style.min.css\";i:332;s:23:\"playlist/editor-rtl.css\";i:333;s:27:\"playlist/editor-rtl.min.css\";i:334;s:19:\"playlist/editor.css\";i:335;s:23:\"playlist/editor.min.css\";i:336;s:22:\"playlist/style-rtl.css\";i:337;s:26:\"playlist/style-rtl.min.css\";i:338;s:18:\"playlist/style.css\";i:339;s:22:\"playlist/style.min.css\";i:340;s:35:\"post-author-biography/style-rtl.css\";i:341;s:39:\"post-author-biography/style-rtl.min.css\";i:342;s:31:\"post-author-biography/style.css\";i:343;s:35:\"post-author-biography/style.min.css\";i:344;s:30:\"post-author-name/style-rtl.css\";i:345;s:34:\"post-author-name/style-rtl.min.css\";i:346;s:26:\"post-author-name/style.css\";i:347;s:30:\"post-author-name/style.min.css\";i:348;s:26:\"post-author/editor-rtl.css\";i:349;s:30:\"post-author/editor-rtl.min.css\";i:350;s:22:\"post-author/editor.css\";i:351;s:26:\"post-author/editor.min.css\";i:352;s:25:\"post-author/style-rtl.css\";i:353;s:29:\"post-author/style-rtl.min.css\";i:354;s:21:\"post-author/style.css\";i:355;s:25:\"post-author/style.min.css\";i:356;s:33:\"post-comments-count/style-rtl.css\";i:357;s:37:\"post-comments-count/style-rtl.min.css\";i:358;s:29:\"post-comments-count/style.css\";i:359;s:33:\"post-comments-count/style.min.css\";i:360;s:33:\"post-comments-form/editor-rtl.css\";i:361;s:37:\"post-comments-form/editor-rtl.min.css\";i:362;s:29:\"post-comments-form/editor.css\";i:363;s:33:\"post-comments-form/editor.min.css\";i:364;s:32:\"post-comments-form/style-rtl.css\";i:365;s:36:\"post-comments-form/style-rtl.min.css\";i:366;s:28:\"post-comments-form/style.css\";i:367;s:32:\"post-comments-form/style.min.css\";i:368;s:32:\"post-comments-link/style-rtl.css\";i:369;s:36:\"post-comments-link/style-rtl.min.css\";i:370;s:28:\"post-comments-link/style.css\";i:371;s:32:\"post-comments-link/style.min.css\";i:372;s:26:\"post-content/style-rtl.css\";i:373;s:30:\"post-content/style-rtl.min.css\";i:374;s:22:\"post-content/style.css\";i:375;s:26:\"post-content/style.min.css\";i:376;s:23:\"post-date/style-rtl.css\";i:377;s:27:\"post-date/style-rtl.min.css\";i:378;s:19:\"post-date/style.css\";i:379;s:23:\"post-date/style.min.css\";i:380;s:27:\"post-excerpt/editor-rtl.css\";i:381;s:31:\"post-excerpt/editor-rtl.min.css\";i:382;s:23:\"post-excerpt/editor.css\";i:383;s:27:\"post-excerpt/editor.min.css\";i:384;s:26:\"post-excerpt/style-rtl.css\";i:385;s:30:\"post-excerpt/style-rtl.min.css\";i:386;s:22:\"post-excerpt/style.css\";i:387;s:26:\"post-excerpt/style.min.css\";i:388;s:34:\"post-featured-image/editor-rtl.css\";i:389;s:38:\"post-featured-image/editor-rtl.min.css\";i:390;s:30:\"post-featured-image/editor.css\";i:391;s:34:\"post-featured-image/editor.min.css\";i:392;s:33:\"post-featured-image/style-rtl.css\";i:393;s:37:\"post-featured-image/style-rtl.min.css\";i:394;s:29:\"post-featured-image/style.css\";i:395;s:33:\"post-featured-image/style.min.css\";i:396;s:34:\"post-navigation-link/style-rtl.css\";i:397;s:38:\"post-navigation-link/style-rtl.min.css\";i:398;s:30:\"post-navigation-link/style.css\";i:399;s:34:\"post-navigation-link/style.min.css\";i:400;s:27:\"post-template/style-rtl.css\";i:401;s:31:\"post-template/style-rtl.min.css\";i:402;s:23:\"post-template/style.css\";i:403;s:27:\"post-template/style.min.css\";i:404;s:24:\"post-terms/style-rtl.css\";i:405;s:28:\"post-terms/style-rtl.min.css\";i:406;s:20:\"post-terms/style.css\";i:407;s:24:\"post-terms/style.min.css\";i:408;s:31:\"post-time-to-read/style-rtl.css\";i:409;s:35:\"post-time-to-read/style-rtl.min.css\";i:410;s:27:\"post-time-to-read/style.css\";i:411;s:31:\"post-time-to-read/style.min.css\";i:412;s:24:\"post-title/style-rtl.css\";i:413;s:28:\"post-title/style-rtl.min.css\";i:414;s:20:\"post-title/style.css\";i:415;s:24:\"post-title/style.min.css\";i:416;s:26:\"preformatted/style-rtl.css\";i:417;s:30:\"preformatted/style-rtl.min.css\";i:418;s:22:\"preformatted/style.css\";i:419;s:26:\"preformatted/style.min.css\";i:420;s:24:\"pullquote/editor-rtl.css\";i:421;s:28:\"pullquote/editor-rtl.min.css\";i:422;s:20:\"pullquote/editor.css\";i:423;s:24:\"pullquote/editor.min.css\";i:424;s:23:\"pullquote/style-rtl.css\";i:425;s:27:\"pullquote/style-rtl.min.css\";i:426;s:19:\"pullquote/style.css\";i:427;s:23:\"pullquote/style.min.css\";i:428;s:23:\"pullquote/theme-rtl.css\";i:429;s:27:\"pullquote/theme-rtl.min.css\";i:430;s:19:\"pullquote/theme.css\";i:431;s:23:\"pullquote/theme.min.css\";i:432;s:30:\"query-no-results/style-rtl.css\";i:433;s:34:\"query-no-results/style-rtl.min.css\";i:434;s:26:\"query-no-results/style.css\";i:435;s:30:\"query-no-results/style.min.css\";i:436;s:39:\"query-pagination-numbers/editor-rtl.css\";i:437;s:43:\"query-pagination-numbers/editor-rtl.min.css\";i:438;s:35:\"query-pagination-numbers/editor.css\";i:439;s:39:\"query-pagination-numbers/editor.min.css\";i:440;s:31:\"query-pagination/editor-rtl.css\";i:441;s:35:\"query-pagination/editor-rtl.min.css\";i:442;s:27:\"query-pagination/editor.css\";i:443;s:31:\"query-pagination/editor.min.css\";i:444;s:30:\"query-pagination/style-rtl.css\";i:445;s:34:\"query-pagination/style-rtl.min.css\";i:446;s:26:\"query-pagination/style.css\";i:447;s:30:\"query-pagination/style.min.css\";i:448;s:25:\"query-title/style-rtl.css\";i:449;s:29:\"query-title/style-rtl.min.css\";i:450;s:21:\"query-title/style.css\";i:451;s:25:\"query-title/style.min.css\";i:452;s:25:\"query-total/style-rtl.css\";i:453;s:29:\"query-total/style-rtl.min.css\";i:454;s:21:\"query-total/style.css\";i:455;s:25:\"query-total/style.min.css\";i:456;s:20:\"query/editor-rtl.css\";i:457;s:24:\"query/editor-rtl.min.css\";i:458;s:16:\"query/editor.css\";i:459;s:20:\"query/editor.min.css\";i:460;s:19:\"quote/style-rtl.css\";i:461;s:23:\"quote/style-rtl.min.css\";i:462;s:15:\"quote/style.css\";i:463;s:19:\"quote/style.min.css\";i:464;s:19:\"quote/theme-rtl.css\";i:465;s:23:\"quote/theme-rtl.min.css\";i:466;s:15:\"quote/theme.css\";i:467;s:19:\"quote/theme.min.css\";i:468;s:23:\"read-more/style-rtl.css\";i:469;s:27:\"read-more/style-rtl.min.css\";i:470;s:19:\"read-more/style.css\";i:471;s:23:\"read-more/style.min.css\";i:472;s:18:\"rss/editor-rtl.css\";i:473;s:22:\"rss/editor-rtl.min.css\";i:474;s:14:\"rss/editor.css\";i:475;s:18:\"rss/editor.min.css\";i:476;s:17:\"rss/style-rtl.css\";i:477;s:21:\"rss/style-rtl.min.css\";i:478;s:13:\"rss/style.css\";i:479;s:17:\"rss/style.min.css\";i:480;s:21:\"search/editor-rtl.css\";i:481;s:25:\"search/editor-rtl.min.css\";i:482;s:17:\"search/editor.css\";i:483;s:21:\"search/editor.min.css\";i:484;s:20:\"search/style-rtl.css\";i:485;s:24:\"search/style-rtl.min.css\";i:486;s:16:\"search/style.css\";i:487;s:20:\"search/style.min.css\";i:488;s:20:\"search/theme-rtl.css\";i:489;s:24:\"search/theme-rtl.min.css\";i:490;s:16:\"search/theme.css\";i:491;s:20:\"search/theme.min.css\";i:492;s:24:\"separator/editor-rtl.css\";i:493;s:28:\"separator/editor-rtl.min.css\";i:494;s:20:\"separator/editor.css\";i:495;s:24:\"separator/editor.min.css\";i:496;s:23:\"separator/style-rtl.css\";i:497;s:27:\"separator/style-rtl.min.css\";i:498;s:19:\"separator/style.css\";i:499;s:23:\"separator/style.min.css\";i:500;s:23:\"separator/theme-rtl.css\";i:501;s:27:\"separator/theme-rtl.min.css\";i:502;s:19:\"separator/theme.css\";i:503;s:23:\"separator/theme.min.css\";i:504;s:24:\"shortcode/editor-rtl.css\";i:505;s:28:\"shortcode/editor-rtl.min.css\";i:506;s:20:\"shortcode/editor.css\";i:507;s:24:\"shortcode/editor.min.css\";i:508;s:24:\"site-logo/editor-rtl.css\";i:509;s:28:\"site-logo/editor-rtl.min.css\";i:510;s:20:\"site-logo/editor.css\";i:511;s:24:\"site-logo/editor.min.css\";i:512;s:23:\"site-logo/style-rtl.css\";i:513;s:27:\"site-logo/style-rtl.min.css\";i:514;s:19:\"site-logo/style.css\";i:515;s:23:\"site-logo/style.min.css\";i:516;s:27:\"site-tagline/editor-rtl.css\";i:517;s:31:\"site-tagline/editor-rtl.min.css\";i:518;s:23:\"site-tagline/editor.css\";i:519;s:27:\"site-tagline/editor.min.css\";i:520;s:26:\"site-tagline/style-rtl.css\";i:521;s:30:\"site-tagline/style-rtl.min.css\";i:522;s:22:\"site-tagline/style.css\";i:523;s:26:\"site-tagline/style.min.css\";i:524;s:25:\"site-title/editor-rtl.css\";i:525;s:29:\"site-title/editor-rtl.min.css\";i:526;s:21:\"site-title/editor.css\";i:527;s:25:\"site-title/editor.min.css\";i:528;s:24:\"site-title/style-rtl.css\";i:529;s:28:\"site-title/style-rtl.min.css\";i:530;s:20:\"site-title/style.css\";i:531;s:24:\"site-title/style.min.css\";i:532;s:26:\"social-link/editor-rtl.css\";i:533;s:30:\"social-link/editor-rtl.min.css\";i:534;s:22:\"social-link/editor.css\";i:535;s:26:\"social-link/editor.min.css\";i:536;s:27:\"social-links/editor-rtl.css\";i:537;s:31:\"social-links/editor-rtl.min.css\";i:538;s:23:\"social-links/editor.css\";i:539;s:27:\"social-links/editor.min.css\";i:540;s:26:\"social-links/style-rtl.css\";i:541;s:30:\"social-links/style-rtl.min.css\";i:542;s:22:\"social-links/style.css\";i:543;s:26:\"social-links/style.min.css\";i:544;s:21:\"spacer/editor-rtl.css\";i:545;s:25:\"spacer/editor-rtl.min.css\";i:546;s:17:\"spacer/editor.css\";i:547;s:21:\"spacer/editor.min.css\";i:548;s:20:\"spacer/style-rtl.css\";i:549;s:24:\"spacer/style-rtl.min.css\";i:550;s:16:\"spacer/style.css\";i:551;s:20:\"spacer/style.min.css\";i:552;s:23:\"tab-list/editor-rtl.css\";i:553;s:27:\"tab-list/editor-rtl.min.css\";i:554;s:19:\"tab-list/editor.css\";i:555;s:23:\"tab-list/editor.min.css\";i:556;s:22:\"tab-list/style-rtl.css\";i:557;s:26:\"tab-list/style-rtl.min.css\";i:558;s:18:\"tab-list/style.css\";i:559;s:22:\"tab-list/style.min.css\";i:560;s:23:\"tab-panel/style-rtl.css\";i:561;s:27:\"tab-panel/style-rtl.min.css\";i:562;s:19:\"tab-panel/style.css\";i:563;s:23:\"tab-panel/style.min.css\";i:564;s:20:\"table/editor-rtl.css\";i:565;s:24:\"table/editor-rtl.min.css\";i:566;s:16:\"table/editor.css\";i:567;s:20:\"table/editor.min.css\";i:568;s:19:\"table/style-rtl.css\";i:569;s:23:\"table/style-rtl.min.css\";i:570;s:15:\"table/style.css\";i:571;s:19:\"table/style.min.css\";i:572;s:19:\"table/theme-rtl.css\";i:573;s:23:\"table/theme-rtl.min.css\";i:574;s:15:\"table/theme.css\";i:575;s:19:\"table/theme.min.css\";i:576;s:18:\"tabs/style-rtl.css\";i:577;s:22:\"tabs/style-rtl.min.css\";i:578;s:14:\"tabs/style.css\";i:579;s:18:\"tabs/style.min.css\";i:580;s:23:\"tag-cloud/style-rtl.css\";i:581;s:27:\"tag-cloud/style-rtl.min.css\";i:582;s:19:\"tag-cloud/style.css\";i:583;s:23:\"tag-cloud/style.min.css\";i:584;s:28:\"template-part/editor-rtl.css\";i:585;s:32:\"template-part/editor-rtl.min.css\";i:586;s:24:\"template-part/editor.css\";i:587;s:28:\"template-part/editor.min.css\";i:588;s:27:\"template-part/theme-rtl.css\";i:589;s:31:\"template-part/theme-rtl.min.css\";i:590;s:23:\"template-part/theme.css\";i:591;s:27:\"template-part/theme.min.css\";i:592;s:24:\"term-count/style-rtl.css\";i:593;s:28:\"term-count/style-rtl.min.css\";i:594;s:20:\"term-count/style.css\";i:595;s:24:\"term-count/style.min.css\";i:596;s:30:\"term-description/style-rtl.css\";i:597;s:34:\"term-description/style-rtl.min.css\";i:598;s:26:\"term-description/style.css\";i:599;s:30:\"term-description/style.min.css\";i:600;s:23:\"term-name/style-rtl.css\";i:601;s:27:\"term-name/style-rtl.min.css\";i:602;s:19:\"term-name/style.css\";i:603;s:23:\"term-name/style.min.css\";i:604;s:28:\"term-template/editor-rtl.css\";i:605;s:32:\"term-template/editor-rtl.min.css\";i:606;s:24:\"term-template/editor.css\";i:607;s:28:\"term-template/editor.min.css\";i:608;s:27:\"term-template/style-rtl.css\";i:609;s:31:\"term-template/style-rtl.min.css\";i:610;s:23:\"term-template/style.css\";i:611;s:27:\"term-template/style.min.css\";i:612;s:27:\"text-columns/editor-rtl.css\";i:613;s:31:\"text-columns/editor-rtl.min.css\";i:614;s:23:\"text-columns/editor.css\";i:615;s:27:\"text-columns/editor.min.css\";i:616;s:26:\"text-columns/style-rtl.css\";i:617;s:30:\"text-columns/style-rtl.min.css\";i:618;s:22:\"text-columns/style.css\";i:619;s:26:\"text-columns/style.min.css\";i:620;s:19:\"verse/style-rtl.css\";i:621;s:23:\"verse/style-rtl.min.css\";i:622;s:15:\"verse/style.css\";i:623;s:19:\"verse/style.min.css\";i:624;s:20:\"video/editor-rtl.css\";i:625;s:24:\"video/editor-rtl.min.css\";i:626;s:16:\"video/editor.css\";i:627;s:20:\"video/editor.min.css\";i:628;s:19:\"video/style-rtl.css\";i:629;s:23:\"video/style-rtl.min.css\";i:630;s:15:\"video/style.css\";i:631;s:19:\"video/style.min.css\";i:632;s:19:\"video/theme-rtl.css\";i:633;s:23:\"video/theme-rtl.min.css\";i:634;s:15:\"video/theme.css\";i:635;s:19:\"video/theme.min.css\";}}','on');
INSERT INTO `wp_options` VALUES (124,'_site_transient_timeout_wp_theme_files_patterns-2f8072ba7f05975316159bd5107d2f59','1796986545','off');
INSERT INTO `wp_options` VALUES (125,'_site_transient_wp_theme_files_patterns-2f8072ba7f05975316159bd5107d2f59','a:2:{s:7:\"version\";s:3:\"1.0\";s:8:\"patterns\";a:57:{s:13:\"about-row.php\";a:5:{s:5:\"title\";s:9:\"About Row\";s:4:\"slug\";s:15:\"ipsum/about-row\";s:11:\"description\";s:126:\"An about section on an inverted band. The blog’s story runs beside the author’s square portrait, under a fit-text heading.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"about\";}}s:19:\"archive-columns.php\";a:6:{s:5:\"title\";s:15:\"Archive Columns\";s:4:\"slug\";s:21:\"ipsum/archive-columns\";s:11:\"description\";s:135:\"Featured image beside title and meta in a responsive row. The image takes a fixed width on desktop and the full width on small screens.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:19:\"archive-compact.php\";a:6:{s:5:\"title\";s:15:\"Archive Compact\";s:4:\"slug\";s:21:\"ipsum/archive-compact\";s:11:\"description\";s:85:\"The Standard listing without images. Each post shows its title, meta, and an excerpt.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:16:\"archive-full.php\";a:6:{s:5:\"title\";s:12:\"Archive Full\";s:4:\"slug\";s:18:\"ipsum/archive-full\";s:11:\"description\";s:135:\"A listing of whole posts, like the home feed. Each post shows its featured image, title, meta, full content, and the conversation link.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:16:\"archive-lead.php\";a:6:{s:5:\"title\";s:12:\"Archive Lead\";s:4:\"slug\";s:18:\"ipsum/archive-lead\";s:11:\"description\";s:106:\"A section lead. It has a small Manrope label over the five latest posts in the compact, imageless listing.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:19:\"archive-minimal.php\";a:6:{s:5:\"title\";s:15:\"Archive Minimal\";s:4:\"slug\";s:21:\"ipsum/archive-minimal\";s:11:\"description\";s:52:\"Big post titles and a whisper of meta, nothing else.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:24:\"archive-photographic.php\";a:6:{s:5:\"title\";s:20:\"Archive Photographic\";s:4:\"slug\";s:26:\"ipsum/archive-photographic\";s:11:\"description\";s:84:\"The images lead: a grid of square photographs with small captions of title and date.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:18:\"archive-simple.php\";a:6:{s:5:\"title\";s:14:\"Archive Simple\";s:4:\"slug\";s:20:\"ipsum/archive-simple\";s:11:\"description\";s:155:\"A lean chronological list of titles, dates, categories, and reading time. It inherits the template’s query, so turn that off when using it inside a page.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:20:\"archive-standard.php\";a:6:{s:5:\"title\";s:16:\"Archive Standard\";s:4:\"slug\";s:22:\"ipsum/archive-standard\";s:11:\"description\";s:107:\"The classic listing. Each post shows its featured image, title, meta, and an excerpt with a Read more link.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:5:\"posts\";}s:10:\"blockTypes\";a:1:{i:0;s:10:\"core/query\";}}s:18:\"contact-say-hi.php\";a:5:{s:5:\"title\";s:14:\"Contact Say Hi\";s:4:\"slug\";s:20:\"ipsum/contact-say-hi\";s:11:\"description\";s:105:\"A centered contact invitation. A display heading with the reach-out link sits over a row of social icons.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"contact\";}}s:18:\"cta-membership.php\";a:6:{s:5:\"title\";s:25:\"Membership Call to Action\";s:4:\"slug\";s:20:\"ipsum/cta-membership\";s:11:\"description\";s:107:\"A membership invitation on a tinted card. It has the site screenshot cover above the pitch and two buttons.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:14:\"call-to-action\";}s:8:\"keywords\";a:4:{i:0;s:9:\"subscribe\";i:1;s:10:\"newsletter\";i:2;s:4:\"join\";i:3;s:6:\"signup\";}}s:14:\"cta-search.php\";a:5:{s:5:\"title\";s:21:\"Search Call to Action\";s:4:\"slug\";s:16:\"ipsum/cta-search\";s:11:\"description\";s:66:\"A search invitation, with a display heading over the search field.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:14:\"call-to-action\";}}s:15:\"events-list.php\";a:5:{s:5:\"title\";s:11:\"Events List\";s:4:\"slug\";s:17:\"ipsum/events-list\";s:11:\"description\";s:115:\"A stack of event rows under dotted rules. Each row has the title, date and place, with a reserve link on the right.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:4:\"text\";}}s:19:\"footer-centered.php\";a:6:{s:5:\"title\";s:15:\"Footer Centered\";s:4:\"slug\";s:21:\"ipsum/footer-centered\";s:11:\"description\";s:111:\"A centered footer on an inverted card. The site name runs large over the tagline, with the credit line beneath.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"footer\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/footer\";}}s:17:\"footer-social.php\";a:6:{s:5:\"title\";s:13:\"Footer Social\";s:4:\"slug\";s:19:\"ipsum/footer-social\";s:11:\"description\";s:106:\"A centered footer. It has the social icons over the site title in uppercase, with the credit line beneath.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"footer\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/footer\";}}s:20:\"footer-subscribe.php\";a:6:{s:5:\"title\";s:16:\"Footer Subscribe\";s:4:\"slug\";s:22:\"ipsum/footer-subscribe\";s:11:\"description\";s:135:\"A footer that leads with the subscribe invitation, over the credit line. The inverted card holds a quiet pitch and a full-width button.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"footer\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/footer\";}}s:15:\"footer-wide.php\";a:6:{s:5:\"title\";s:11:\"Footer Wide\";s:4:\"slug\";s:17:\"ipsum/footer-wide\";s:11:\"description\";s:141:\"The default footer stretched to the wide width, with the credit line and social links at either end of the row. The sidebar templates use it.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"footer\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/footer\";}}s:10:\"footer.php\";a:6:{s:5:\"title\";s:6:\"Footer\";s:4:\"slug\";s:12:\"ipsum/footer\";s:11:\"description\";s:85:\"The theme’s default footer, with the credit line and social links in a compact row.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"footer\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/footer\";}}s:16:\"format-audio.php\";a:6:{s:5:\"title\";s:12:\"Format Audio\";s:4:\"slug\";s:18:\"ipsum/format-audio\";s:11:\"description\";s:96:\"An audio-format post body. It has cover art, a title and a one-line description over the player.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:17:\"ipsum_post-format\";}s:8:\"keywords\";a:5:{i:0;s:5:\"audio\";i:1;s:7:\"podcast\";i:2;s:7:\"episode\";i:3;s:5:\"music\";i:4;s:6:\"player\";}}s:15:\"format-link.php\";a:6:{s:5:\"title\";s:11:\"Format Link\";s:4:\"slug\";s:17:\"ipsum/format-link\";s:11:\"description\";s:106:\"A link-format post body. It has a bold line about the destination, with the link set off by a dotted rule.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:17:\"ipsum_post-format\";}s:8:\"keywords\";a:3:{i:0;s:4:\"link\";i:1;s:8:\"bookmark\";i:2;s:3:\"url\";}}s:21:\"gallery-grid-full.php\";a:5:{s:5:\"title\";s:17:\"Gallery Grid Full\";s:4:\"slug\";s:23:\"ipsum/gallery-grid-full\";s:11:\"description\";s:91:\"The square photo grid at full width, with a text tile linking to the gallery’s Instagram.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"gallery\";}}s:21:\"gallery-grid-wide.php\";a:5:{s:5:\"title\";s:17:\"Gallery Grid Wide\";s:4:\"slug\";s:23:\"ipsum/gallery-grid-wide\";s:11:\"description\";s:91:\"The square photo grid at band width, with a text tile linking to the gallery’s Instagram.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"gallery\";}}s:16:\"gallery-grid.php\";a:5:{s:5:\"title\";s:12:\"Gallery Grid\";s:4:\"slug\";s:18:\"ipsum/gallery-grid\";s:11:\"description\";s:92:\"A square photo grid at reading width, with a text tile linking to the gallery’s Instagram.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"gallery\";}}s:23:\"gallery-offset-full.php\";a:5:{s:5:\"title\";s:19:\"Gallery Offset Full\";s:4:\"slug\";s:25:\"ipsum/gallery-offset-full\";s:11:\"description\";s:107:\"The offset gallery at full width. Its three columns hold photographs with rounded corners, in mixed ratios.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"gallery\";}}s:18:\"gallery-offset.php\";a:5:{s:5:\"title\";s:14:\"Gallery Offset\";s:4:\"slug\";s:20:\"ipsum/gallery-offset\";s:11:\"description\";s:74:\"Three offset columns of photographs with rounded corners, in mixed ratios.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:7:\"gallery\";}}s:20:\"header-collapsed.php\";a:6:{s:5:\"title\";s:16:\"Header Collapsed\";s:4:\"slug\";s:22:\"ipsum/header-collapsed\";s:11:\"description\";s:114:\"Header with the site logo, title and tagline on the left and the navigation always collapsed behind a menu button.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"header\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:18:\"header-default.php\";a:6:{s:5:\"title\";s:14:\"Header Default\";s:4:\"slug\";s:20:\"ipsum/header-default\";s:11:\"description\";s:106:\"The theme’s default header, with the site title and tagline on the left and the navigation on the right.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"header\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:17:\"header-sticky.php\";a:6:{s:5:\"title\";s:13:\"Header Sticky\";s:4:\"slug\";s:19:\"ipsum/header-sticky\";s:11:\"description\";s:72:\"A sticky full-width header bar with the site logo, title and navigation.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"header\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:19:\"header-vertical.php\";a:6:{s:5:\"title\";s:15:\"Header Vertical\";s:4:\"slug\";s:21:\"ipsum/header-vertical\";s:11:\"description\";s:125:\"A sticky header rail as tall as the screen. It has the menu button on top, with the site title running vertically beneath it.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:6:\"header\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:17:\"hero-colophon.php\";a:7:{s:5:\"title\";s:13:\"Hero Colophon\";s:4:\"slug\";s:19:\"ipsum/hero-colophon\";s:11:\"description\";s:121:\"A tinted blogger card introducing the person behind the blog. It has the site icon, a greeting, a short bio and the menu.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:3:{i:0;s:6:\"banner\";i:1;s:5:\"about\";i:2;s:6:\"header\";}s:8:\"keywords\";a:4:{i:0;s:5:\"about\";i:1;s:6:\"author\";i:2;s:3:\"bio\";i:3;s:12:\"introduction\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:17:\"hero-epigraph.php\";a:7:{s:5:\"title\";s:13:\"Hero Epigraph\";s:4:\"slug\";s:19:\"ipsum/hero-epigraph\";s:11:\"description\";s:134:\"A full-height opening statement. The site title and menu sit on top, over one oversized line about the blog and an invitation to read.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:2:{i:0;s:6:\"banner\";i:1;s:6:\"header\";}s:8:\"keywords\";a:4:{i:0;s:5:\"intro\";i:1;s:7:\"welcome\";i:2;s:9:\"statement\";i:3;s:7:\"landing\";}s:10:\"blockTypes\";a:1:{i:0;s:25:\"core/template-part/header\";}}s:14:\"hidden-404.php\";a:5:{s:5:\"title\";s:3:\"404\";s:4:\"slug\";s:16:\"ipsum/hidden-404\";s:11:\"description\";s:136:\"The 404 template. It has the theme header, a “Page not found.” heading and a short note over the search field, and the theme footer.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:3:\"404\";}}s:26:\"hidden-archive-sidebar.php\";a:5:{s:5:\"title\";s:20:\"All Archives Sidebar\";s:4:\"slug\";s:28:\"ipsum/hidden-archive-sidebar\";s:11:\"description\";s:227:\"The All Archives Sidebar template. It has the archive title and the Archive Simple listing beside the Sidebar part on the wide width, between the theme header and the wide theme footer, with the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:3:{i:0;s:7:\"archive\";i:1;s:8:\"category\";i:2;s:3:\"tag\";}}s:18:\"hidden-archive.php\";a:5:{s:5:\"title\";s:12:\"All Archives\";s:4:\"slug\";s:20:\"ipsum/hidden-archive\";s:11:\"description\";s:202:\"The All Archives template for categories, tags, authors and dates. It has the theme header, the archive title over the Archive Compact listing, the theme footer, and the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:3:{i:0;s:7:\"archive\";i:1;s:8:\"category\";i:2;s:3:\"tag\";}}s:19:\"hidden-comments.php\";a:4:{s:5:\"title\";s:8:\"Comments\";s:4:\"slug\";s:21:\"ipsum/hidden-comments\";s:11:\"description\";s:215:\"The comments section of the Single Posts templates. It has a heading with the comment count, the comments with pagination, and the comment form. Each comment shows its avatar, author, date, and edit and reply links.\";s:8:\"inserter\";b:0;}s:24:\"hidden-index-sidebar.php\";a:5:{s:5:\"title\";s:13:\"Index Sidebar\";s:4:\"slug\";s:26:\"ipsum/hidden-index-sidebar\";s:11:\"description\";s:217:\"The Index Sidebar template. It has the latest posts in full, as in Archive Full, beside the Sidebar part on the wide width, between the theme header and the wide theme footer, with the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:2:{i:0;s:5:\"index\";i:1;s:4:\"home\";}}s:16:\"hidden-index.php\";a:5:{s:5:\"title\";s:5:\"Index\";s:4:\"slug\";s:18:\"ipsum/hidden-index\";s:11:\"description\";s:185:\"The Index template, also the blog home. It has the theme header, the latest posts in the Archive Full listing with pagination, the theme footer, and the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:2:{i:0;s:5:\"index\";i:1;s:4:\"home\";}}s:23:\"hidden-keep-reading.php\";a:4:{s:5:\"title\";s:12:\"Keep Reading\";s:4:\"slug\";s:25:\"ipsum/hidden-keep-reading\";s:11:\"description\";s:161:\"The end of the Single Posts templates. It has a small “Keep Reading” label over the three latest other posts, each a title and how long ago it was published.\";s:8:\"inserter\";b:0;}s:24:\"hidden-page-no-title.php\";a:5:{s:5:\"title\";s:14:\"Pages No Title\";s:4:\"slug\";s:26:\"ipsum/hidden-page-no-title\";s:11:\"description\";s:193:\"The Pages No Title template, for pages built from patterns. It has the theme header, the page content with no title or featured image, the theme footer, and the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:4:\"page\";}}s:23:\"hidden-page-sidebar.php\";a:5:{s:5:\"title\";s:13:\"Pages Sidebar\";s:4:\"slug\";s:25:\"ipsum/hidden-page-sidebar\";s:11:\"description\";s:209:\"The Pages Sidebar template. It has the featured image, title and content beside the Sidebar part on the wide width, between the theme header and the wide theme footer, with the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:4:\"page\";}}s:15:\"hidden-page.php\";a:5:{s:5:\"title\";s:5:\"Pages\";s:4:\"slug\";s:17:\"ipsum/hidden-page\";s:11:\"description\";s:142:\"The Pages template. It has the theme header, the featured image, title and content, the theme footer, and the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:4:\"page\";}}s:21:\"hidden-search-bar.php\";a:4:{s:5:\"title\";s:10:\"Search Bar\";s:4:\"slug\";s:23:\"ipsum/hidden-search-bar\";s:11:\"description\";s:177:\"The Search Bar template part. It has a search button on the right that opens into a field. Most templates place it after the theme footer and pin it to the bottom of the screen.\";s:8:\"inserter\";b:0;}s:17:\"hidden-search.php\";a:5:{s:5:\"title\";s:14:\"Search Results\";s:4:\"slug\";s:19:\"ipsum/hidden-search\";s:11:\"description\";s:208:\"The Search Results template. It has the theme header, the results title over the search field, the matching posts in the Archive Compact listing with a no-results message and pagination, and the theme footer.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:6:\"search\";}}s:18:\"hidden-sidebar.php\";a:4:{s:5:\"title\";s:7:\"Sidebar\";s:4:\"slug\";s:20:\"ipsum/hidden-sidebar\";s:11:\"description\";s:196:\"The Sidebar template part. It has the categories list and the five latest posts, each a title and how long ago it was published. The sidebar templates place it in a column beside the main content.\";s:8:\"inserter\";b:0;}s:25:\"hidden-single-sidebar.php\";a:5:{s:5:\"title\";s:20:\"Single Posts Sidebar\";s:4:\"slug\";s:27:\"ipsum/hidden-single-sidebar\";s:11:\"description\";s:250:\"The Single Posts Sidebar template. It has the post with its tags, author card, Comments and Keep Reading sections beside the Sidebar part on the wide width, between the theme header and the wide theme footer, with the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:6:\"single\";}}s:17:\"hidden-single.php\";a:5:{s:5:\"title\";s:12:\"Single Posts\";s:4:\"slug\";s:19:\"ipsum/hidden-single\";s:11:\"description\";s:234:\"The Single Posts template. It has the theme header, the featured image, title, date and categories, content, tags and author card, then the Comments and Keep Reading sections, the theme footer, and the search bar pinned to the bottom.\";s:8:\"inserter\";b:0;s:13:\"templateTypes\";a:1:{i:0;s:6:\"single\";}}s:14:\"kind-words.php\";a:6:{s:5:\"title\";s:10:\"Kind Words\";s:4:\"slug\";s:16:\"ipsum/kind-words\";s:11:\"description\";s:114:\"Two reader testimonials on tinted cards. Each quote has an avatar with rounded corners and a one-line attribution.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:12:\"testimonials\";}s:8:\"keywords\";a:3:{i:0;s:12:\"testimonials\";i:1;s:7:\"reviews\";i:2;s:6:\"quotes\";}}s:22:\"navigation-overlay.php\";a:6:{s:5:\"title\";s:18:\"Navigation Overlay\";s:4:\"slug\";s:24:\"ipsum/navigation-overlay\";s:11:\"description\";s:143:\"The theme’s default navigation overlay, on an inverted background. It has a centered logo, site title and tagline, and a large vertical menu.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"navigation\";}s:10:\"blockTypes\";a:1:{i:0;s:37:\"core/template-part/navigation-overlay\";}}s:20:\"overlay-contents.php\";a:7:{s:5:\"title\";s:16:\"Overlay Contents\";s:4:\"slug\";s:22:\"ipsum/overlay-contents\";s:11:\"description\";s:143:\"A navigation overlay that works as the site’s table of contents. It has a large menu with its submenus in view and a search field underneath.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"navigation\";}s:8:\"keywords\";a:5:{i:0;s:4:\"menu\";i:1;s:7:\"submenu\";i:2;s:8:\"contents\";i:3;s:7:\"sitemap\";i:4;s:6:\"search\";}s:10:\"blockTypes\";a:1:{i:0;s:37:\"core/template-part/navigation-overlay\";}}s:19:\"overlay-profile.php\";a:7:{s:5:\"title\";s:15:\"Overlay Profile\";s:4:\"slug\";s:21:\"ipsum/overlay-profile\";s:11:\"description\";s:146:\"A navigation overlay led by the author. It has the author’s avatar, name and role over the menu, extra links, and a full-width subscribe button.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"navigation\";}s:8:\"keywords\";a:4:{i:0;s:4:\"menu\";i:1;s:6:\"author\";i:2;s:7:\"profile\";i:3;s:9:\"subscribe\";}s:10:\"blockTypes\";a:1:{i:0;s:37:\"core/template-part/navigation-overlay\";}}s:12:\"page-bio.php\";a:8:{s:5:\"title\";s:8:\"Page Bio\";s:4:\"slug\";s:14:\"ipsum/page-bio\";s:11:\"description\";s:96:\"An inverted bio card. It has a portrait beside the name, a short introduction, and social links.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"ipsum_page\";}s:8:\"keywords\";a:3:{i:0;s:5:\"about\";i:1;s:6:\"author\";i:2;s:7:\"profile\";}s:10:\"blockTypes\";a:1:{i:0;s:17:\"core/post-content\";}s:9:\"postTypes\";a:1:{i:0;s:4:\"page\";}}s:18:\"page-blog-home.php\";a:7:{s:5:\"title\";s:14:\"Page Blog Home\";s:4:\"slug\";s:20:\"ipsum/page-blog-home\";s:11:\"description\";s:108:\"A blog home as a page. It has the opening statement, the latest posts in full, and the subscribe invitation.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"ipsum_page\";}s:10:\"blockTypes\";a:1:{i:0;s:17:\"core/post-content\";}s:9:\"postTypes\";a:1:{i:0;s:4:\"page\";}}s:13:\"page-soon.php\";a:8:{s:5:\"title\";s:11:\"Coming Soon\";s:4:\"slug\";s:15:\"ipsum/page-soon\";s:11:\"description\";s:125:\"A full-height coming soon cover. It has the tagline as the headline, a short note from the author, and a button to subscribe.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:10:\"ipsum_page\";}s:8:\"keywords\";a:4:{i:0;s:6:\"launch\";i:1;s:7:\"landing\";i:2;s:11:\"maintenance\";i:3;s:11:\"placeholder\";}s:10:\"blockTypes\";a:1:{i:0;s:17:\"core/post-content\";}s:9:\"postTypes\";a:1:{i:0;s:4:\"page\";}}s:20:\"text-alternating.php\";a:6:{s:5:\"title\";s:16:\"Text Alternating\";s:4:\"slug\";s:22:\"ipsum/text-alternating\";s:11:\"description\";s:71:\"Rows that alternate image and text, to introduce the blog’s sections.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:2:{i:0;s:4:\"text\";i:1;s:5:\"about\";}s:8:\"keywords\";a:4:{i:0;s:5:\"media\";i:1;s:5:\"image\";i:2;s:8:\"sections\";i:3;s:8:\"features\";}}s:13:\"text-faqs.php\";a:5:{s:5:\"title\";s:9:\"Text FAQs\";s:4:\"slug\";s:15:\"ipsum/text-faqs\";s:11:\"description\";s:106:\"Questions and answers in accordions. They’re stacked flush with dotted rules, and the first one is open.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:4:\"text\";}}s:23:\"text-statement-wide.php\";a:5:{s:5:\"title\";s:19:\"Text Statement Wide\";s:4:\"slug\";s:25:\"ipsum/text-statement-wide\";s:11:\"description\";s:110:\"The statement at band width, without the card. It has the quotation mark and one oversized line, left aligned.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:4:\"text\";}}s:18:\"text-statement.php\";a:5:{s:5:\"title\";s:14:\"Text Statement\";s:4:\"slug\";s:20:\"ipsum/text-statement\";s:11:\"description\";s:121:\"A one-line statement on an inverted card. It has the opening quotation mark on top, centered, and room for a single link.\";s:13:\"viewportWidth\";i:1280;s:10:\"categories\";a:1:{i:0;s:4:\"text\";}}}}','off');
INSERT INTO `wp_options` VALUES (126,'_transient_doing_cron','1796984745.9757969379425048828125','on');
/*!40000 ALTER TABLE `wp_options` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_postmeta`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_postmeta` (
  `meta_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `post_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `meta_key` varchar(255) DEFAULT NULL,
  `meta_value` longtext DEFAULT NULL,
  PRIMARY KEY (`meta_id`),
  KEY `post_id` (`post_id`),
  KEY `meta_key` (`meta_key`(191))
) ENGINE=InnoDB AUTO_INCREMENT=3 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_postmeta` WRITE;
/*!40000 ALTER TABLE `wp_postmeta` DISABLE KEYS */;
INSERT INTO `wp_postmeta` VALUES (1,2,'_wp_page_template','default');
INSERT INTO `wp_postmeta` VALUES (2,3,'_wp_page_template','default');
/*!40000 ALTER TABLE `wp_postmeta` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_posts`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_posts` (
  `ID` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `post_author` bigint(20) unsigned NOT NULL DEFAULT 0,
  `post_date` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `post_date_gmt` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `post_content` longtext NOT NULL,
  `post_title` text NOT NULL,
  `post_excerpt` text NOT NULL,
  `post_status` varchar(20) NOT NULL DEFAULT 'publish',
  `comment_status` varchar(20) NOT NULL DEFAULT 'open',
  `ping_status` varchar(20) NOT NULL DEFAULT 'open',
  `post_password` varchar(255) NOT NULL DEFAULT '',
  `post_name` varchar(200) NOT NULL DEFAULT '',
  `to_ping` text NOT NULL,
  `pinged` text NOT NULL,
  `post_modified` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `post_modified_gmt` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `post_content_filtered` longtext NOT NULL,
  `post_parent` bigint(20) unsigned NOT NULL DEFAULT 0,
  `guid` varchar(255) NOT NULL DEFAULT '',
  `menu_order` int(11) NOT NULL DEFAULT 0,
  `post_type` varchar(20) NOT NULL DEFAULT 'post',
  `post_mime_type` varchar(100) NOT NULL DEFAULT '',
  `comment_count` bigint(20) NOT NULL DEFAULT 0,
  PRIMARY KEY (`ID`),
  KEY `post_name` (`post_name`(191)),
  KEY `type_status_date` (`post_type`,`post_status`,`post_date`,`ID`),
  KEY `post_parent` (`post_parent`),
  KEY `post_author` (`post_author`),
  KEY `type_status_author` (`post_type`,`post_status`,`post_author`)
) ENGINE=InnoDB AUTO_INCREMENT=4 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_posts` WRITE;
/*!40000 ALTER TABLE `wp_posts` DISABLE KEYS */;
INSERT INTO `wp_posts` VALUES (1,1,'2026-12-11 10:25:45','2026-12-11 10:25:45','<!-- wp:paragraph -->\n<p>Welcome to WordPress. This is your first post. Edit or delete it, then start writing!</p>\n<!-- /wp:paragraph -->','Hello world!','','publish','open','open','','hello-world','','','2026-12-11 10:25:45','2026-12-11 10:25:45','',0,'http://default-install.test/?p=1',0,'post','',1);
INSERT INTO `wp_posts` VALUES (2,1,'2026-12-11 10:25:45','2026-12-11 10:25:45','<!-- wp:paragraph -->\n<p>This is an example page. It\'s different from a blog post because it will stay in one place and will show up in your site navigation (in most themes). Most people start with an About page that introduces them to potential site visitors. It might say something like this:</p>\n<!-- /wp:paragraph -->\n\n<!-- wp:quote -->\n<blockquote class=\"wp-block-quote\">\n<!-- wp:paragraph -->\n<p>Hi there! I\'m a bike messenger by day, aspiring actor by night, and this is my website. I live in Los Angeles, have a great dog named Jack, and I like pi&#241;a coladas. (And gettin\' caught in the rain.)</p>\n<!-- /wp:paragraph -->\n</blockquote>\n<!-- /wp:quote -->\n\n<!-- wp:paragraph -->\n<p>...or something like this:</p>\n<!-- /wp:paragraph -->\n\n<!-- wp:quote -->\n<blockquote class=\"wp-block-quote\">\n<!-- wp:paragraph -->\n<p>The XYZ Doohickey Company was founded in 1971, and has been providing quality doohickeys to the public ever since. Located in Gotham City, XYZ employs over 2,000 people and does all kinds of awesome things for the Gotham community.</p>\n<!-- /wp:paragraph -->\n</blockquote>\n<!-- /wp:quote -->\n\n<!-- wp:paragraph -->\n<p>As a new WordPress user, you should go to <a href=\"http://default-install.test/wp-admin/\">your dashboard</a> to delete this page and create new pages for your content. Have fun!</p>\n<!-- /wp:paragraph -->','Sample Page','','publish','closed','open','','sample-page','','','2026-12-11 10:25:45','2026-12-11 10:25:45','',0,'http://default-install.test/?page_id=2',0,'page','',0);
INSERT INTO `wp_posts` VALUES (3,1,'2026-12-11 10:25:45','2026-12-11 10:25:45','<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Who we are</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>Our website address is: http://default-install.test.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Comments</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>When visitors leave comments on the site we collect the data shown in the comments form, and also the visitor&#8217;s IP address and browser user agent string to help spam detection.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>An anonymized string created from your email address (also called a hash) may be provided to the Gravatar service to see if you are using it. The Gravatar service privacy policy is available here: https://automattic.com/privacy/. After approval of your comment, your profile picture is visible to the public in the context of your comment.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Media</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>If you upload images to the website, you should avoid uploading images with embedded location data (EXIF GPS) included. Visitors to the website can download and extract any location data from images on the website.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Cookies</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>If you leave a comment on our site you may opt-in to saving your name, email address and website in cookies. These are for your convenience so that you do not have to fill in your details again when you leave another comment. These cookies will last for one year.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>If you visit our login page, we will set a temporary cookie to determine if your browser accepts cookies. This cookie contains no personal data and is discarded when you close your browser.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>When you log in, we will also set up several cookies to save your login information and your screen display choices. Login cookies last for two days, and screen options cookies last for a year. If you select &quot;Remember Me&quot;, your login will persist for two weeks. If you log out of your account, the login cookies will be removed.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>If you edit or publish an article, an additional cookie will be saved in your browser. This cookie includes no personal data and simply indicates the post ID of the article you just edited. It expires after 1 day.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Embedded content from other websites</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>Articles on this site may include embedded content (e.g. videos, images, articles, etc.). Embedded content from other websites behaves in the exact same way as if the visitor has visited the other website.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>These websites may collect data about you, use cookies, embed additional third-party tracking, and monitor your interaction with that embedded content, including tracking your interaction with the embedded content if you have an account and are logged in to that website.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Who we share your data with</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>If you request a password reset, your IP address will be included in the reset email.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">How long we retain your data</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>If you leave a comment, the comment and its metadata are retained indefinitely. This is so we can recognize and approve any follow-up comments automatically instead of holding them in a moderation queue.</p>\n<!-- /wp:paragraph -->\n<!-- wp:paragraph -->\n<p>For users that register on our website (if any), we also store the personal information they provide in their user profile. All users can see, edit, or delete their personal information at any time (except they cannot change their username). Website administrators can also see and edit that information.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">What rights you have over your data</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>If you have an account on this site, or have left comments, you can request to receive an exported file of the personal data we hold about you, including any data you have provided to us. You can also request that we erase any personal data we hold about you. This does not include any data we are obliged to keep for administrative, legal, or security purposes.</p>\n<!-- /wp:paragraph -->\n<!-- wp:heading -->\n<h2 class=\"wp-block-heading\">Where your data is sent</h2>\n<!-- /wp:heading -->\n<!-- wp:paragraph -->\n<p><strong class=\"privacy-policy-tutorial\">Suggested text: </strong>Visitor comments may be checked through an automated spam detection service.</p>\n<!-- /wp:paragraph -->\n','Privacy Policy','','draft','closed','open','','privacy-policy','','','2026-12-11 10:25:45','2026-12-11 10:25:45','',0,'http://default-install.test/?page_id=3',0,'page','',0);
/*!40000 ALTER TABLE `wp_posts` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_term_relationships`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_term_relationships` (
  `object_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `term_taxonomy_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `term_order` int(11) NOT NULL DEFAULT 0,
  PRIMARY KEY (`object_id`,`term_taxonomy_id`),
  KEY `term_taxonomy_id` (`term_taxonomy_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_term_relationships` WRITE;
/*!40000 ALTER TABLE `wp_term_relationships` DISABLE KEYS */;
INSERT INTO `wp_term_relationships` VALUES (1,1,0);
/*!40000 ALTER TABLE `wp_term_relationships` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_term_taxonomy`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_term_taxonomy` (
  `term_taxonomy_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `term_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `taxonomy` varchar(32) NOT NULL DEFAULT '',
  `description` longtext NOT NULL,
  `parent` bigint(20) unsigned NOT NULL DEFAULT 0,
  `count` bigint(20) NOT NULL DEFAULT 0,
  PRIMARY KEY (`term_taxonomy_id`),
  UNIQUE KEY `term_id_taxonomy` (`term_id`,`taxonomy`),
  KEY `taxonomy` (`taxonomy`)
) ENGINE=InnoDB AUTO_INCREMENT=2 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_term_taxonomy` WRITE;
/*!40000 ALTER TABLE `wp_term_taxonomy` DISABLE KEYS */;
INSERT INTO `wp_term_taxonomy` VALUES (1,1,'category','',0,1);
/*!40000 ALTER TABLE `wp_term_taxonomy` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_termmeta`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_termmeta` (
  `meta_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `term_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `meta_key` varchar(255) DEFAULT NULL,
  `meta_value` longtext DEFAULT NULL,
  PRIMARY KEY (`meta_id`),
  KEY `term_id` (`term_id`),
  KEY `meta_key` (`meta_key`(191))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_termmeta` WRITE;
/*!40000 ALTER TABLE `wp_termmeta` DISABLE KEYS */;
/*!40000 ALTER TABLE `wp_termmeta` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_terms`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_terms` (
  `term_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `name` varchar(200) NOT NULL DEFAULT '',
  `slug` varchar(200) NOT NULL DEFAULT '',
  `term_group` bigint(10) NOT NULL DEFAULT 0,
  PRIMARY KEY (`term_id`),
  KEY `slug` (`slug`(191)),
  KEY `name` (`name`(191))
) ENGINE=InnoDB AUTO_INCREMENT=2 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_terms` WRITE;
/*!40000 ALTER TABLE `wp_terms` DISABLE KEYS */;
INSERT INTO `wp_terms` VALUES (1,'Uncategorized','uncategorized',0);
/*!40000 ALTER TABLE `wp_terms` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_usermeta`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_usermeta` (
  `umeta_id` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `user_id` bigint(20) unsigned NOT NULL DEFAULT 0,
  `meta_key` varchar(255) DEFAULT NULL,
  `meta_value` longtext DEFAULT NULL,
  PRIMARY KEY (`umeta_id`),
  KEY `user_id` (`user_id`),
  KEY `meta_key` (`meta_key`(191))
) ENGINE=InnoDB AUTO_INCREMENT=17 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_usermeta` WRITE;
/*!40000 ALTER TABLE `wp_usermeta` DISABLE KEYS */;
INSERT INTO `wp_usermeta` VALUES (1,1,'nickname','admin');
INSERT INTO `wp_usermeta` VALUES (2,1,'first_name','');
INSERT INTO `wp_usermeta` VALUES (3,1,'last_name','');
INSERT INTO `wp_usermeta` VALUES (4,1,'description','');
INSERT INTO `wp_usermeta` VALUES (5,1,'rich_editing','true');
INSERT INTO `wp_usermeta` VALUES (6,1,'syntax_highlighting','true');
INSERT INTO `wp_usermeta` VALUES (7,1,'infinite_scrolling','true');
INSERT INTO `wp_usermeta` VALUES (8,1,'comment_shortcuts','false');
INSERT INTO `wp_usermeta` VALUES (9,1,'admin_color','modern');
INSERT INTO `wp_usermeta` VALUES (10,1,'use_ssl','0');
INSERT INTO `wp_usermeta` VALUES (11,1,'show_admin_bar_front','true');
INSERT INTO `wp_usermeta` VALUES (12,1,'locale','');
INSERT INTO `wp_usermeta` VALUES (13,1,'wp_capabilities','a:1:{s:13:\"administrator\";b:1;}');
INSERT INTO `wp_usermeta` VALUES (14,1,'wp_user_level','10');
INSERT INTO `wp_usermeta` VALUES (15,1,'dismissed_wp_pointers','');
INSERT INTO `wp_usermeta` VALUES (16,1,'show_welcome_panel','1');
/*!40000 ALTER TABLE `wp_usermeta` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
DROP TABLE IF EXISTS `wp_users`;
/*!40101 SET @saved_cs_client     = @@character_set_client */;
/*!40101 SET character_set_client = utf8mb4 */;
CREATE TABLE `wp_users` (
  `ID` bigint(20) unsigned NOT NULL AUTO_INCREMENT,
  `user_login` varchar(60) NOT NULL DEFAULT '',
  `user_pass` varchar(255) NOT NULL DEFAULT '',
  `user_nicename` varchar(50) NOT NULL DEFAULT '',
  `user_email` varchar(100) NOT NULL DEFAULT '',
  `user_url` varchar(100) NOT NULL DEFAULT '',
  `user_registered` datetime NOT NULL DEFAULT '0000-00-00 00:00:00',
  `user_activation_key` varchar(255) NOT NULL DEFAULT '',
  `user_status` int(11) NOT NULL DEFAULT 0,
  `display_name` varchar(250) NOT NULL DEFAULT '',
  PRIMARY KEY (`ID`),
  KEY `user_login_key` (`user_login`),
  KEY `user_nicename` (`user_nicename`),
  KEY `user_email` (`user_email`)
) ENGINE=InnoDB AUTO_INCREMENT=2 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;
/*!40101 SET character_set_client = @saved_cs_client */;

SET @OLD_AUTOCOMMIT=@@AUTOCOMMIT, @@AUTOCOMMIT=0;
LOCK TABLES `wp_users` WRITE;
/*!40000 ALTER TABLE `wp_users` DISABLE KEYS */;
INSERT INTO `wp_users` VALUES (1,'admin','$wp$2y$12$KOrZbg/7HOlxxZirXAP20eECxGhpmnFoOLdWjyK9TLUZ4k1NRAx.2','admin','admin@default-install.test','http://default-install.test','2026-12-11 10:25:45','',0,'admin');
/*!40000 ALTER TABLE `wp_users` ENABLE KEYS */;
UNLOCK TABLES;
COMMIT;
SET AUTOCOMMIT=@OLD_AUTOCOMMIT;
/*!40103 SET TIME_ZONE=@OLD_TIME_ZONE */;

/*!40101 SET SQL_MODE=@OLD_SQL_MODE */;
/*!40014 SET FOREIGN_KEY_CHECKS=@OLD_FOREIGN_KEY_CHECKS */;
/*!40014 SET UNIQUE_CHECKS=@OLD_UNIQUE_CHECKS */;
/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
/*M!100616 SET NOTE_VERBOSITY=@OLD_NOTE_VERBOSITY */;

