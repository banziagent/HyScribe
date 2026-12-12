#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records random content requests as PHP answers them (`/random/`, the
# archives under it, `?random=1`, searches with `random`), as
# crates/hyscribe-http/tests/golden/random.tsv:
#   structure|category base|tag base|page on front|page for posts|random base|off<TAB>hex(path and query)<TAB>status<TAB>location<TAB>X-Robots-Tag
# reference/rewrite/permalinks.php is installed as a must-use plugin for the
# run and removed after; it sets the permalink options and the random base
# by filter, and `off` turns the redirect off. The install's one published
# post leaves the redirect no choice (pages are not recorded: a redirect or
# its absence is what is asked here), and its published page "sample-page"
# and post "hello-world" take the base when it is theirs; its draft page
# "privacy-policy" does not. Page views write to the database, so start from
# a fresh db.sh up, then php.sh up. It also writes random-types.tsv, which
# post types registered with which arguments are randomable.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
BASE="${HYSCRIBE_PHP_URL:-http://127.0.0.1:8081}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-http/tests/golden/random.tsv"
MU=/var/www/html/wp-content/mu-plugins
TMP=$(mktemp)
HEADERS=$(mktemp)
cleanup() {
  rm -f "$TMP" "$HEADERS"
  "$DOCKER" exec "$NAME" rm -f "$MU/hyscribe-permalinks.php"
}
trap cleanup EXIT
"$DOCKER" exec "$NAME" mkdir -p "$MU"
"$DOCKER" exec -i "$NAME" sh -c "cat > $MU/hyscribe-permalinks.php" < "$ROOT/reference/rewrite/permalinks.php"

PATHS=(
  /random/ /random /random/category/uncategorized/ /random/category/nope/ /random/tag/nope/ /random/author/admin/
  /random/author/nobody/ /random/type/aside/ /random/type/standard/ /random/page/2/ /random/feed/ /random/hello-world/
  '/random/?s=hello' '/random/?s=hello&x=1' '/random/category/uncategorized/?s=hello' '/random/?s=' '/random/?s[]=a' '/random/?post_type=attachment' '/random/category/uncategorized/?post_type=attachment' '/random/?post_type=page'
  '/?random=1&post_type=post' '/?random=1&post_type[]=page' '/?random=1&post_type[]=post&post_type[]=page' '/?random=1&post_type=any' '/?random=1&post_type=nonexistent' '/?random=1&post_type=page,post' '/random/?post_type=any' '/random/?post_type=nonexistent' '/random/?post_type[]=attachment' '/random/?post_type[]=post' '/random/?post_type=post' '/random/category/uncategorized/?post_type=page' '/?random[]=1' '/?random[]=' '/?random[a]=b' '/random/?random[]=1' '/?random[]=1&s=hello' '/search/hello/?random[]=1' '/?random[0][]=1'
  '/search/hello/?random=1' '/search/hello+world/?random=1' '/search/caf%C3%A9/?random=1' '/search/a%20b/page/2/?random=1' '/index.php/search/hello/?random=1'
  '/index.php/search/caf%C3%A9/?random=1' '/index.php/random/' '/search/hello/?random=1&s=x' '/random/category/uncategorized/?s=hello&category_name=news' '/random/tag/foo/?s=a&tag=bar'
  '/?random=1' '/?random=1&s=hello' '/?random=1&s=hello&paged=2' '/?random=1&cat=1' '/?random=1&cat=99' '/?random=1&author=1'
  '/?random=1&tag=nope' '/?random=1&category_name=uncategorized' '/?random=1&post_type=page' '/?random=1&post_type=attachment'
  '/?random=1&p=1' '/?random=1&name=hello-world' '/?random=1&page_id=2' '/?random=1&page_id=3' '/?random=1&pagename=sample-page/child' '/?random=1&pagename=sample-page' '/?random=1&feed=rss2'
  '/?random=1&robots=1' '/?random=1&m=2026' '/?random=1&year=1999' '/?random=1&paged=2' '/?random=1&error=404' '/?random=0'
  '/?random=' '/?random=1&s=a%0d%0aLocation:%20http://evil.test/' '/?random=1&s=http://evil.test/'
  '/?random=1&s=//evil.test/' '/hello-world/?random=1' '/random/index.php' /random/category/ /any/ /random2/
)
SETUPS=('/%postname%/|||||' '/%postname%/||||||off' '/%postname%/|||||any|' '/index.php/%postname%/|||||any|' '/%postname%/|||||hello-world|'
  '/%postname%/|||||sample-page|' '/%postname%/|||||privacy-policy|' '/%year%/%postname%/|||||hello-world|' '|||||'
  '/%postname%/|||2||' '/%postname%/|||0|2||' '/%postname%/|topics|labels|||' '/index.php/%postname%/|||||' '/%postname%/|||||sample-page|off')
: > "$OUT"
for setup in "${SETUPS[@]}"; do
  for path in "${PATHS[@]}"; do
    curl -g -s -D "$HEADERS" -o "$TMP" -H "X-HyScribe-Permalinks: $setup" "$BASE$path" > /dev/null
    status=$(head -n 1 "$HEADERS" | cut -d ' ' -f 2)
    location=$(grep -i '^location:' "$HEADERS" | cut -d ' ' -f 2 | tr -d '\r' || true)
    robots=$(grep -i '^x-robots-tag:' "$HEADERS" | cut -d ' ' -f 2- | tr -d '\r' || true)
    printf '%s\t%s\t%s\t%s\t%s\n' "$setup" "$(printf '%s' "$path" | xxd -p | tr -d '\n')" "$status" "$location" "$robots" >> "$OUT"
  done
done
"$DOCKER" exec -i "$NAME" php /dev/stdin < "$ROOT/reference/random/types-golden.php" > "$ROOT/crates/hyscribe-http/tests/golden/random-types.tsv"
wc -l "$OUT" "$ROOT/crates/hyscribe-http/tests/golden/random-types.tsv"
