#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the default install fixture: a plain WordPress install with nothing
# changed, dumped to fixtures/default-install/<version>/database.sql.
# A version written <old>-upgraded-<new> is instead the committed <old> dump
# upgraded by WordPress <new>: wp_upgrade(), as upgrade.php?step=1 runs it,
# then the db_upgraded step of the next admin page (wp-admin/admin.php).
# A version written <version>-<theme> is the committed <version> dump with
# that theme (one that is its own parent) active instead of the one the
# installer chose: 7.2 installs Ipsum, while a site upgraded from 7.0 or 7.1
# keeps Twenty Twenty-Five.
#
# Usage: reference/default-install/build.sh [wordpress-version ...]
#   (default: every fixture; rebuilding one changes its hashes, so name
#   only the new ones)
# Needs docker (or podman with DOCKER=podman) and network access.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
MARIADB_IMAGE="${MARIADB_IMAGE:-mariadb:11.8@sha256:f9c8e1499321d4fef75cd16828bfa6e64a108710ab50c27a27e27812f22afc24}"
CLI_IMAGE="${CLI_IMAGE:-wordpress:cli-php8.4}"
# The dates the build writes move to this time (pin-time.php): the 7.1.3
# fixture's install, around which the tests' clocks are set.
INSTALL_AT="${INSTALL_AT:-2026-10-27 08:08:15}"
VERSIONS=("$@")
if [ ${#VERSIONS[@]} -eq 0 ]; then
  VERSIONS=(7.0.0 7.0.7 7.1.3 7.1.5 7.2 7.2-twentytwentyfive 7.1.3-upgraded-7.2)
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
NAME="hyscribe-ref-$$"
DB_PASSWORD="reference-only"

cleanup() {
  "$DOCKER" rm -fv "$NAME-db" >/dev/null 2>&1 || true
  "$DOCKER" network rm "$NAME" >/dev/null 2>&1 || true
}
trap cleanup EXIT

"$DOCKER" network create "$NAME" >/dev/null
"$DOCKER" run -d --name "$NAME-db" --network "$NAME" \
  -e MARIADB_ROOT_PASSWORD="$DB_PASSWORD" "$MARIADB_IMAGE" >/dev/null

until "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" -e 'SELECT 1' >/dev/null 2>&1; do
  sleep 1
done

for version in "${VERSIONS[@]}"; do
  case "$version" in
    *[!0-9.a-z-]* | "") echo "not a WordPress version: $version" >&2; exit 2 ;;
  esac
  db="wp_${version//[.-]/_}"
  out="$ROOT/fixtures/default-install/$version"
  "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" -e "DROP DATABASE IF EXISTS $db; CREATE DATABASE $db CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_520_ci"
  start=$(date +%s) base=()

  case "$version" in
    *-upgraded-*)
      from="${version%-upgraded-*}" to="${version#*-upgraded-}"
      base=(-v "$ROOT/fixtures/default-install/$from/database.sql:/base.sql:ro")
      test -f "$ROOT/fixtures/default-install/$from/database.sql" || { echo "no fixture for $from" >&2; exit 1; }
      "$DOCKER" exec -i "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" "$db" < "$ROOT/fixtures/default-install/$from/database.sql"
      mkdir -p "$out"
      # What an administrator's click on "Update WordPress Database" runs,
      # then the first lines of the next admin page.
      "$DOCKER" run --rm --network "$NAME" --user 33:33 -e HOME=/tmp "$CLI_IMAGE" sh -euc "
        cd /tmp
        wp() { php -d memory_limit=1G /usr/local/bin/wp \"\$@\"; }
        wp core download --version=$to --locale=en_US --path=/tmp/wp --quiet
        wp config create --path=/tmp/wp --dbname=$db --dbuser=root --dbpass=$DB_PASSWORD --dbhost=$NAME-db --skip-check --quiet
        wp option get db_version --path=/tmp/wp
        wp core update-db --path=/tmp/wp
        wp eval --path=/tmp/wp '
          if ( get_option( \"db_upgraded\" ) ) {
            flush_rewrite_rules();
            update_option( \"db_upgraded\", false );
            do_action( \"after_db_upgrade\" );
          }
        '
        wp core version --path=/tmp/wp --extra
        wp option get db_version --path=/tmp/wp
      " | tee "$out/install.log"
      ;;
    *-*)
      from="${version%%-*}" theme="${version#*-}"
      base=(-v "$ROOT/fixtures/default-install/$from/database.sql:/base.sql:ro")
      test -f "$ROOT/fixtures/default-install/$from/database.sql" || { echo "no fixture for $from" >&2; exit 1; }
      "$DOCKER" exec -i "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" "$db" < "$ROOT/fixtures/default-install/$from/database.sql"
      # The theme active, as a site that kept it through its upgrades has
      # it: its pattern cache instead of the installed theme's, written by
      # the next page load as for the installed theme.
      "$DOCKER" exec "$NAME-db" mariadb -uroot -p"$DB_PASSWORD" "$db" -e "
        UPDATE wp_options SET option_value = '$theme' WHERE option_name IN ('template', 'stylesheet');
        DELETE FROM wp_options WHERE option_name LIKE '\\_site\\_transient\\_%wp\\_theme\\_files\\_patterns-%'"
      mkdir -p "$out"
      "$DOCKER" run --rm --network "$NAME" --user 33:33 -e HOME=/tmp "$CLI_IMAGE" sh -euc "
        cd /tmp
        wp() { php -d memory_limit=1G /usr/local/bin/wp \"\$@\"; }
        wp core download --version=$from --locale=en_US --path=/tmp/wp --quiet
        wp config create --path=/tmp/wp --dbname=$db --dbuser=root --dbpass=$DB_PASSWORD --dbhost=$NAME-db --skip-check --quiet
        wp eval --path=/tmp/wp 'echo get_template(), \" \", get_stylesheet(), \"\\n\";'
        wp core version --path=/tmp/wp --extra
        wp option get db_version --path=/tmp/wp
      " | tee "$out/install.log"
      ;;
    *)
      mkdir -p "$out"
      # Same answers a person gives wp-admin/install.php on a fresh site.
      "$DOCKER" run --rm --network "$NAME" --user 33:33 -e HOME=/tmp "$CLI_IMAGE" sh -euc "
        cd /tmp
        wp() { php -d memory_limit=1G /usr/local/bin/wp \"\$@\"; }
        wp core download --version=$version --locale=en_US --path=/tmp/wp --quiet
        wp config create --path=/tmp/wp --dbname=$db --dbuser=root --dbpass=$DB_PASSWORD --dbhost=$NAME-db --skip-check --quiet
        wp core install --path=/tmp/wp --url=http://default-install.test --title='HyScribe Default Install' \\
          --admin_user=admin --admin_password=reference-only-password --admin_email=admin@default-install.test --skip-email
        wp core version --path=/tmp/wp --extra
        wp option get db_version --path=/tmp/wp
      " | tee "$out/install.log"
      ;;
  esac

  "$DOCKER" exec "$NAME-db" mariadb-dump -uroot -p"$DB_PASSWORD" \
    --skip-dump-date --skip-extended-insert --order-by-primary --hex-blob=false \
    --skip-comments "$db" > "$out/database.sql"
  "$DOCKER" run --rm -i -v "$ROOT/reference/default-install/pin-time.php:/pin-time.php:ro" ${base[@]+"${base[@]}"} \
    "$CLI_IMAGE" php /pin-time.php "$start" "$INSTALL_AT" ${base[@]+/base.sql} < "$out/database.sql" > "$out/database.pinned"
  mv "$out/database.pinned" "$out/database.sql"
  echo "wrote $out/database.sql"
done
