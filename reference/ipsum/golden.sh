#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records the pieces of Ipsum, WordPress 7.2's default theme, that are code
# in its functions.php, from the PHP WordPress oracle
# (reference/default-install/php.sh up), with Ipsum active through
# reference/themes/theme.php (a must-use plugin, removed after):
#   bindings: its block bindings source `ipsum/comments-cta` over posts
#     inserted and rolled back, into
#     crates/hyscribe-render/tests/golden/ipsum-bindings.tsv
#   search: the Search block's markup with and without an ARIA label, as a
#     block of Ipsum and of Twenty Twenty-Five renders it, into
#     crates/hyscribe-render/tests/golden/ipsum-search.tsv
# Only reads.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
GOLDEN="$ROOT/crates/hyscribe-render/tests/golden"
MU=/var/www/html/wp-content/mu-plugins

"$DOCKER" exec "$NAME" mkdir -p "$MU"
trap '"$DOCKER" exec "$NAME" rm -f "$MU/hyscribe-theme.php"' EXIT
"$DOCKER" exec -i "$NAME" sh -c "cat > $MU/hyscribe-theme.php" < "$ROOT/reference/themes/theme.php"
"$DOCKER" exec -i -e HYSCRIBE_THEME=ipsum "$NAME" php < "$ROOT/reference/ipsum/bindings-golden.php" > "$GOLDEN/ipsum-bindings.tsv"
wc -l "$GOLDEN/ipsum-bindings.tsv"
: > "$GOLDEN/ipsum-search.tsv"
for slug in ipsum twentytwentyfive; do
  "$DOCKER" exec -i -e HYSCRIBE_THEME="$slug" "$NAME" php < "$ROOT/reference/ipsum/search-golden.php" >> "$GOLDEN/ipsum-search.tsv"
done
wc -l "$GOLDEN/ipsum-search.tsv"
