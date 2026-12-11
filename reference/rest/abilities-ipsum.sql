-- SPDX-License-Identifier: AGPL-3.0-or-later
--
-- What reference/rest/golden.sh adds for abilities-ipsum.list and takes out
-- after: Ipsum as the active theme, in mysqldump's form so the tests read it
-- too (the default install has Twenty Twenty-Five active).
DELETE FROM wp_options WHERE option_name IN ('template', 'stylesheet');
INSERT INTO `wp_options` VALUES (9921,'template','ipsum','on'),(9922,'stylesheet','ipsum','on');
-- cleanup
DELETE FROM wp_options WHERE option_id IN (9921, 9922);
-- Not in mysqldump's form (no backticks): the tests read the lines above only.
INSERT INTO wp_options VALUES (41,'template','twentytwentyfive','on'),(42,'stylesheet','twentytwentyfive','on');
