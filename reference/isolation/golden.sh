#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records the PHP oracle's Document-Isolation-Policy header (WordPress 7.2)
# on the screens that upload media in the browser, for the requests of
# reference/isolation/cases.list, as
# crates/hyscribe-http/tests/golden/isolation.tsv:
#   the case's five columns<TAB>status<TAB>the header's value or -
# The user's saved media library mode is set in the database before each
# case and deleted after the run. isolation-scripts.tsv beside it keeps each 200
# answer's script tags (reference/isolation/scripts.py), with the pipeline's. Needs reference/default-install/php.sh up
# over a fresh db.sh up (the block theme of the fixture); take both down after.
set -euo pipefail
BASE="${HYSCRIBE_PHP_URL:-http://127.0.0.1:8081}"
DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
DB="${HYSCRIBE_DB_CONTAINER:-hyscribe-default-install-db}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-http/tests/golden/isolation.tsv"
SCRIPTS="$ROOT/crates/hyscribe-http/tests/golden/isolation-scripts.tsv"
BODY=$(mktemp)
MU=/var/www/html/wp-content/mu-plugins
HEAD=$(mktemp)
sql() { "$DOCKER" exec -i "$DB" mariadb -uroot -preference-only wordpress; }
cleanup() {
  rm -f "$HEAD" "$BODY"
  echo "DELETE FROM wp_usermeta WHERE meta_key = 'wp_media_library_mode';" | sql
  "$DOCKER" exec "$NAME" rm -f "$MU/hyscribe-as-role.php"
  "$ROOT/reference/admin-look/look.sh" remove || true
}
trap cleanup EXIT
"$ROOT/reference/admin-look/look.sh" add
"$DOCKER" exec -i "$NAME" sh -c "mkdir -p $MU && cat > $MU/hyscribe-as-role.php" < "$ROOT/reference/admin-menu/as-role.php"
agent() {
  case "$1" in
    chrome137) echo 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36' ;;
    chrome136) echo 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36' ;;
    firefox) echo 'Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0' ;;
    none) echo '' ;;
  esac
}
: > "$OUT"
: > "$SCRIPTS"
grep -v '^#' "$ROOT/reference/isolation/cases.list" | while IFS=$'\t' read -r path role host browser stored; do
  echo "DELETE FROM wp_usermeta WHERE meta_key = 'wp_media_library_mode';" | sql
  if [ "$stored" != - ]; then
    echo "INSERT INTO wp_usermeta (user_id, meta_key, meta_value) VALUES (1, 'wp_media_library_mode', '$stored');" | sql
  fi
  status=$(curl -s -o "$BODY" -D "$HEAD" -w '%{http_code}' -H "Host: $host" -A "$(agent "$browser")" \
    -b "hyscribe_role=$role" "$BASE/wp-admin/$path")
  value=$(grep -i '^document-isolation-policy:' "$HEAD" | cut -d' ' -f2- | tr -d '\r' || true)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$path" "$role" "$host" "$browser" "$stored" "$status" "${value:--}" >> "$OUT"
  if [ "$status" = 200 ]; then
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$path" "$role" "$host" "$browser" "$stored" "$(python3 -I "$ROOT/reference/isolation/scripts.py" < "$BODY" | xxd -p | tr -d '\n')" >> "$SCRIPTS"
  fi
done
wc -l "$OUT"
