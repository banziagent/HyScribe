#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records PHP WordPress 7.2's database upgrade on a 7.1 site, over HTTP, as
# crates/hyscribe-http/tests/golden/upgrade.tsv:
#   name<TAB>path and query<TAB>status<TAB>Location<TAB>hex(body)
# The requests are made in order from a visitor, the first of step 1 upgrading
# the database: the redirects of the admin screens and the Database Update
# Required page before it, the page after it and its "No Update Required".
# Needs the default install oracle over the plain 7.1.3 install, answering as
# http://127.0.0.1:8081, from a fresh db.sh (the upgrade writes; reset after):
#   reference/default-install/db.sh up 7.1.3
#   HYSCRIBE_PHP_HOME=http://127.0.0.1:8081 WORDPRESS_IMAGE=wordpress:7.2-php8.4-apache reference/default-install/php.sh up
#   reference/upgrade/golden.sh
# `reference/upgrade/golden.sh check` compares the options table of the
# database after the upgrade and the next admin page with the fixture
# fixtures/default-install/7.1.3-upgraded-7.2 (reference/upgrade/fixture.sh).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BASE="${HYSCRIBE_PHP_URL:-http://127.0.0.1:${HYSCRIBE_PHP_PORT:-8081}}"
OUT="$ROOT/crates/hyscribe-http/tests/golden/upgrade.tsv"
TMP=$(mktemp)
HEADERS=$(mktemp)
trap 'rm -f "$TMP" "$HEADERS"' EXIT
: > "$OUT"
record() {
  local name=$1 path=$2
  curl -s -D "$HEADERS" -o "$TMP" -H 'Host: 127.0.0.1:8081' "$BASE$path"
  local status location
  status=$(head -n 1 "$HEADERS" | cut -d ' ' -f 2)
  location=$(grep -i '^location:' "$HEADERS" | cut -d ' ' -f 2- | tr -d '\r' || true)
  printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$path" "$status" "$location" "$(xxd -p "$TMP" | tr -d '\n')" >> "$OUT"
}
# Before the upgrade.
record index /wp-admin/index.php
record posts /wp-admin/edit.php?post_type=page\&a=1
record root /wp-admin/
record options /wp-admin/options-general.php
record step0 /wp-admin/upgrade.php
record step0-explicit '/wp-admin/upgrade.php?step=0'
record step0-referer '/wp-admin/upgrade.php?_wp_http_referer=%2Fwp-admin%2Fedit.php%3Fa%3D1'
record step0-referer-outside '/wp-admin/upgrade.php?_wp_http_referer=http%3A%2F%2Fevil.test%2Fx'
record step0-referer-self '/wp-admin/upgrade.php?_wp_http_referer=%2Fwp-admin%2Fupgrade.php%3F_wp_http_referer%3D%252Fwp-admin%252Fupgrade.php'
record step0-referer-markup '/wp-admin/upgrade.php?_wp_http_referer=%2Fwp-admin%2Fedit.php%3Fa%3D%22%3Cb%3E'
record step2 '/wp-admin/upgrade.php?step=2'
record step-text '/wp-admin/upgrade.php?step=abc'
# The upgrade, and after it.
record step1-backto '/wp-admin/upgrade.php?step=1&backto=%2Fwp-admin%2Fedit.php%3Fa%3D1'
record step1-again '/wp-admin/upgrade.php?step=1'
record step1-outside '/wp-admin/upgrade.php?step=1&backto=http%3A%2F%2Fevil.test%2Fx'
record step0-after '/wp-admin/upgrade.php'
record upgrade-db '/wp-admin/upgrade.php?step=upgrade_db'
