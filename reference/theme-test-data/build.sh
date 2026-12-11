#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the Theme Test Data fixture: WordPress's theme test content
# (github.com/WordPress/theme-test-data, formerly the Theme Unit Test)
# imported into a fresh install, with its media. The data has no licence,
# so nothing here is committed: the dump and uploads go to
#   target/fixtures/theme-test-data/<version>/database.sql
#   target/fixtures/theme-test-data/<version>/uploads/
# The data file and the importer plugin are pinned by SHA-256; the
# importer downloads the media from wordpress.com.
#
# Usage: reference/theme-test-data/build.sh [wordpress-version]   (default 7.2)
# A version written <version>-<theme>, such as 7.2-twentytwentyfive, is the
# built <version> fixture with that theme active instead of the one the
# installer chose, as reference/default-install/build.sh makes it, with the
# same uploads.
# Needs docker (or podman with DOCKER=podman) and network access.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
MARIADB_IMAGE="${MARIADB_IMAGE:-mariadb:11.8@sha256:f9c8e1499321d4fef75cd16828bfa6e64a108710ab50c27a27e27812f22afc24}"
CLI_IMAGE="${CLI_IMAGE:-wordpress:cli-php8.4}"
# The dates the build writes move to this time (reference/default-install/
# pin-time.php): the 7.1.3 build's install, around which the tests' clocks
# are set. The imported content keeps its own dates.
INSTALL_AT="${INSTALL_AT:-2026-11-11 05:09:42}"
START=$(date +%s) BASE=()
VERSION="${1:-7.2}"
case "$VERSION" in
  *[!0-9.a-z-]* | "") echo "not a WordPress version: $VERSION" >&2; exit 2 ;;
esac
DATA_COMMIT="b47acf980696897936265182cb684dca648476c7"
DATA_SHA256="457aace6ec93cf77369bbcc6158996e52da8798bd5e39c83d58dfab9b50d64fa"
IMPORTER_VERSION="0.9.7"
IMPORTER_SHA256="d1b4d5c516351a5433fd98a58e1ff965c7822048d63de38840b6c7c506f422a6"

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/target/fixtures/theme-test-data/$VERSION"
NAME="hyscribe-ttd-$$"
DB_PASSWORD="reference-only"
WORK=$(mktemp -d)

cleanup() {
  "$DOCKER" rm -fv "$NAME-db" "$NAME-cli" >/dev/null 2>&1 || true
  "$DOCKER" network rm "$NAME" >/dev/null 2>&1 || true
  rm -rf "$WORK"
}
trap cleanup EXIT

start_db() {
  "$DOCKER" network create "$NAME" >/dev/null
  "$DOCKER" run -d --name "$NAME-db" --network "$NAME" \
    -e MARIADB_ROOT_PASSWORD="$DB_PASSWORD" "$MARIADB_IMAGE" >/dev/null
  until "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" -e 'SELECT 1' >/dev/null 2>&1; do
    sleep 1
  done
  "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" -e "CREATE DATABASE wordpress CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_520_ci"
}

dump() {
  "$DOCKER" exec "$NAME-db" mariadb-dump -uroot -p"$DB_PASSWORD" \
    --skip-dump-date --skip-extended-insert --order-by-primary --hex-blob=false \
    --skip-comments wordpress > "$OUT/database.sql"
  "$DOCKER" run --rm -i -v "$ROOT/reference/default-install/pin-time.php:/pin-time.php:ro" ${BASE[@]+"${BASE[@]}"} \
    "$CLI_IMAGE" php /pin-time.php "$START" "$INSTALL_AT" ${BASE[@]+/base.sql} < "$OUT/database.sql" > "$OUT/database.pinned"
  mv "$OUT/database.pinned" "$OUT/database.sql"
  # WordPress makes this month's uploads folder; it is the pinned month's.
  now="$OUT/uploads/$(date -u -d "@$START" +%Y/%m)" at="$OUT/uploads/$(date -u -d "$INSTALL_AT" +%Y/%m)"
  if [ "$now" != "$at" ] && [ -d "$now" ] && [ -z "$(ls -A "$now")" ] && [ ! -e "$at" ]; then
    rmdir "$now" && mkdir -p "$at"
    rmdir "${now%/*}" 2>/dev/null || true
  fi
  echo "wrote $OUT"
}

case "$VERSION" in
  *-*)
    FROM="$ROOT/target/fixtures/theme-test-data/${VERSION%%-*}" THEME="${VERSION#*-}"
    test -f "$FROM/database.sql" || { echo "build ${VERSION%%-*} first" >&2; exit 1; }
    BASE=(-v "$FROM/database.sql:/base.sql:ro")
    start_db
    "$DOCKER" exec -i "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" wordpress < "$FROM/database.sql"
    # As reference/default-install/build.sh does for <version>-<theme>.
    "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" wordpress -e "
      UPDATE wp_options SET option_value = '$THEME' WHERE option_name IN ('template', 'stylesheet');
      DELETE FROM wp_options WHERE option_name LIKE '\\_site\\_transient\\_%wp\\_theme\\_files\\_patterns-%'"
    "$DOCKER" run --rm --network "$NAME" --user 33:33 -e HOME=/tmp "$CLI_IMAGE" sh -euc "
      cd /tmp
      wp() { php -d memory_limit=1G /usr/local/bin/wp \"\$@\"; }
      wp core download --version=${VERSION%%-*} --locale=en_US --path=/tmp/wp --quiet
      wp config create --path=/tmp/wp --dbname=wordpress --dbuser=root --dbpass=$DB_PASSWORD --dbhost=$NAME-db --skip-check --quiet
      wp eval --path=/tmp/wp 'echo get_template(), \" \", get_stylesheet(), \"\\n\";'
      wp core version --path=/tmp/wp --extra
    " | tee "$WORK/install.log"
    rm -rf "$OUT"
    mkdir -p "$OUT"
    cp "$WORK/install.log" "$OUT/"
    cp -r "$FROM/uploads" "$OUT/uploads"
    dump
    exit 0
    ;;
esac

fetch() {
  curl -fsSL --proto '=https' --tlsv1.2 -o "$WORK/$1" "$2"
  echo "$3  $WORK/$1" | sha256sum -c --quiet -
}
fetch data.xml "https://raw.githubusercontent.com/WordPress/theme-test-data/$DATA_COMMIT/themeunittestdata.wordpress.xml" "$DATA_SHA256"
fetch importer.zip "https://downloads.wordpress.org/plugin/wordpress-importer.$IMPORTER_VERSION.zip" "$IMPORTER_SHA256"
chmod a+rx "$WORK" && chmod a+r "$WORK"/*

start_db

# The default install's answers, then the import, as a person would run it.
"$DOCKER" run --name "$NAME-cli" --network "$NAME" --user 33:33 -e HOME=/tmp \
  -v "$WORK:/data:ro" "$CLI_IMAGE" sh -euc "
    cd /tmp
    wp() { php -d memory_limit=1G /usr/local/bin/wp \"\$@\"; }
    wp core download --version=$VERSION --locale=en_US --path=/tmp/wp --quiet
    wp config create --path=/tmp/wp --dbname=wordpress --dbuser=root --dbpass=$DB_PASSWORD --dbhost=$NAME-db --skip-check --quiet
    wp core install --path=/tmp/wp --url=http://theme-test-data.test --title='HyScribe Theme Test Data' \
      --admin_user=admin --admin_password=reference-only-password --admin_email=admin@theme-test-data.test --skip-email
    wp plugin install /data/importer.zip --activate --path=/tmp/wp
    wp import /data/data.xml --authors=create --path=/tmp/wp --quiet
    wp plugin deactivate wordpress-importer --uninstall --path=/tmp/wp
    wp core version --path=/tmp/wp --extra
  " | tee "$WORK/install.log"

rm -rf "$OUT"
mkdir -p "$OUT"
cp "$WORK/install.log" "$OUT/"
"$DOCKER" cp "$NAME-cli:/tmp/wp/wp-content/uploads" "$OUT/uploads"
dump
