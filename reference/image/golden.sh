#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records image blocks from the PHP WordPress oracle
# (reference/default-install/php.sh up) into
# crates/hyscribe-render/tests/golden/image.tsv, and the image block's
# lightbox into image-lightbox.tsv: one process for each case of
# lightbox-golden.php, as the lightbox keeps its state for the request. The
# lightbox cases insert the attachments 9001 and 9002 and roll them back.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-render/tests/golden/image.tsv"

"$DOCKER" exec -i "$NAME" php < "$ROOT/reference/image/golden.php" > "$OUT"
wc -l "$OUT"

LIGHTBOX="$ROOT/crates/hyscribe-render/tests/golden/image-lightbox.tsv"
count="$("$DOCKER" exec -i -e CASE=count "$NAME" php < "$ROOT/reference/image/lightbox-golden.php")"
: > "$LIGHTBOX"
for ((case = 0; case < count; case++)); do
  "$DOCKER" exec -i -e CASE="$case" "$NAME" php < "$ROOT/reference/image/lightbox-golden.php" >> "$LIGHTBOX"
done
wc -l "$LIGHTBOX"
