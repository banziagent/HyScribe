#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records which comment types PHP's reads leave out (notes and, since
# WordPress 7.2, reactions) into crates/hyscribe-db/tests/golden/comment-types.tsv.
# Needs php.sh up over a fresh db.sh up; its inserts are rolled back.
set -euo pipefail
DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-db/tests/golden/comment-types.tsv"
"$DOCKER" exec -i "$NAME" php /dev/stdin < "$ROOT/reference/comment-types/golden.php" > "$OUT"
wc -l "$OUT"
