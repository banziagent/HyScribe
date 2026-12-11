#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records gallery blocks from the PHP WordPress oracle
# (reference/default-install/php.sh up) into
# crates/hyscribe-render/tests/golden/gallery.tsv, and again with the theme
# supporting disable-layout-styles into gallery-disabled.tsv. Writes nothing.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-render/tests/golden/gallery.tsv"

"$DOCKER" exec -i "$NAME" php < "$ROOT/reference/gallery/golden.php" > "$OUT"
wc -l "$OUT"

DISABLED="$ROOT/crates/hyscribe-render/tests/golden/gallery-disabled.tsv"
"$DOCKER" exec -i -e DISABLE=1 "$NAME" php < "$ROOT/reference/gallery/golden.php" > "$DISABLED"
wc -l "$DISABLED"
