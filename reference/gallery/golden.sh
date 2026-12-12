#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records gallery blocks from the PHP WordPress oracle
# (reference/default-install/php.sh up) into
# crates/hyscribe-render/tests/golden/gallery.tsv, and again with the theme
# supporting disable-layout-styles into gallery-disabled.tsv. Writes nothing.
set -euo pipefail

# With DYNAMIC=1 it records only the galleries of dynamicContent and
# randomOrder, over the Theme Test Data (HYSCRIBE_PHP_DB=wordpress_ttd
# reference/default-install/php.sh up), into gallery-dynamic.tsv.
DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-render/tests/golden/gallery.tsv"

if [ -n "${DYNAMIC:-}" ]; then
  DYN="$ROOT/crates/hyscribe-render/tests/golden/gallery-dynamic.tsv"
  "$DOCKER" exec -i "$NAME" php < "$ROOT/reference/gallery/dynamic-golden.php" > "$DYN"
  wc -l "$DYN"
  exit 0
fi

"$DOCKER" exec -i "$NAME" php < "$ROOT/reference/gallery/golden.php" > "$OUT"
wc -l "$OUT"

DISABLED="$ROOT/crates/hyscribe-render/tests/golden/gallery-disabled.tsv"
"$DOCKER" exec -i -e DISABLE=1 "$NAME" php < "$ROOT/reference/gallery/golden.php" > "$DISABLED"
wc -l "$DISABLED"
