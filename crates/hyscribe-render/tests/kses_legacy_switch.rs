// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `wp_kses_force_legacy_parser` switch, alone in its own test binary
//! because it changes every later `wp_kses()` call in the process.

use hyscribe_render::kses::{set_force_legacy_parser, wp_kses_post};

/// WordPress 7.2 runs the HTML API sanitizer, which drops a script's text
/// with it; the legacy parser keeps the text, as PHP's does with the filter
/// returning true.
#[test]
fn the_filter_picks_the_parser() {
    let input = b"<p>a<script>alert(1)</script>&amp</p>";
    assert_eq!(wp_kses_post(input, b""), b"<p>a&amp;</p>");
    set_force_legacy_parser(true);
    assert_eq!(wp_kses_post(input, b""), b"<p>aalert(1)&amp;amp</p>");
    set_force_legacy_parser(false);
    assert_eq!(wp_kses_post(input, b""), b"<p>a&amp;</p>");
}
