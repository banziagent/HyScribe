#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Records wp_kses() in both of WordPress 7.2's modes, the HTML API sanitizer
# (the default) and the legacy parser (the `wp_kses_force_legacy_parser`
# filter returning true), over the theme's markup, the posts in the
# database, hostile markup and random fragments, for the core contexts and
# two lists of its own, into
# crates/hyscribe-render/tests/golden/kses-modes.tsv.
# Runs in the default install's PHP container (reference/default-install/
# php.sh up). Read only.
set -euo pipefail

DOCKER="${DOCKER:-docker}"
NAME="${HYSCRIBE_PHP_CONTAINER:-hyscribe-default-install-php}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/crates/hyscribe-render/tests/golden/kses-modes.tsv"

"$DOCKER" exec -i "$NAME" php < "$ROOT/reference/kses-modes/golden.php" > "$OUT"
wc -l "$OUT"
