#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the compatibility fixture fixtures/default-install/7.1.3-upgraded-7.2:
# the 7.1.3 install after WordPress 7.2's upgrade.php (db_version 64486, the
# new option wp_random_base, db_upgraded set) and the next admin page (which
# sets db_upgraded back to an empty string, autoloaded), exactly the rows
# reference/writes/actions-upgrade.php records for `admin-upgrade` and
# `admin-upgrade-next-load`. The 7.1.3 install keeps its theme, its pages and
# its permalinks: it is a site that was upgraded, not a new 7.2 install.
#   reference/upgrade/fixture.sh
# Needs only python3. `reference/upgrade/golden.sh check` compares the result
# with PHP 7.2's own upgrade of the 7.1.3 database.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
python3 -I - "$ROOT" <<'PY'
import re, sys, os
root = sys.argv[1]
src = open(f"{root}/fixtures/default-install/7.1.3/database.sql").read()
if "'db_version','61833'" not in src:
    sys.exit("the 7.1.3 dump has no db_version 61833")
src = src.replace("'db_version','61833'", "'db_version','64486'")
m = re.search(r"AUTO_INCREMENT=(\d+) DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_520_ci;\n(?:.*\n){0,3}?.*INSERT INTO `wp_options`", src)
last = None
for row in re.finditer(r"INSERT INTO `wp_options` VALUES \((\d+),", src):
    last = int(row.group(1))
rows = (f"INSERT INTO `wp_options` VALUES ({last + 1},'wp_random_base','','on');\n"
        f"INSERT INTO `wp_options` VALUES ({last + 2},'db_upgraded','','on');\n")
tail = "/*!40000 ALTER TABLE `wp_options` ENABLE KEYS */;"
src = src.replace(tail, rows + tail, 1)
src, n = re.subn(r"(CREATE TABLE `wp_options` \((?:.*\n)*?\) ENGINE=InnoDB AUTO_INCREMENT=)\d+", lambda m: m.group(1) + str(last + 3), src, count=1)
assert n == 1
out = f"{root}/fixtures/default-install/7.1.3-upgraded-7.2"
os.makedirs(out, exist_ok=True)
open(f"{out}/database.sql", "w").write(src)
open(f"{out}/install.log", "w").write("Success: WordPress installed successfully.\nWordPress version: 7.1.3\nDatabase revision: 61833\nUpgraded by WordPress 7.2: 64486\n")
PY
