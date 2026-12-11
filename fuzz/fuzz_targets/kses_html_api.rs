// SPDX-License-Identifier: AGPL-3.0-or-later

//! `wp_kses()` on the HTML API sanitizer (WordPress 7.2's default) accepts
//! any bytes, over the post list or one that also allows templates, special
//! atomic elements, SVG and MathML; read again by the tag processor, its
//! output holds no tag the list leaves out and no event handler attribute.
//! The first byte picks the list. Seeds: `crates/hyscribe-render/tests/hostile/kses`,
//! block attributes nested deep in arrays and delimiters.

#![no_main]

use hyscribe_html::{Namespace, TagProcessor};
use hyscribe_render::kses::{wp_kses_json, wp_kses_post};
use libfuzzer_sys::fuzz_target;

/// The post list's script carrying tags, which must never appear.
const FORBIDDEN: [&[u8]; 9] = [
    b"script",
    b"style",
    b"iframe",
    b"frame",
    b"embed",
    b"base",
    b"link",
    b"meta",
    b"noscript",
];

const LIST: &[u8] = br#"{"p":{"class":true,"style":true,"data-*":true},"a":{"href":true,"title":true},"img":{"src":{"required":true},"alt":true},"pre":{},"textarea":{},"title":{},"xmp":{},"noembed":{},"noframes":{},"template":{},"svg":{"viewbox":true},"circle":{"r":true},"desc":{},"foreignobject":{},"math":{},"mi":{},"mtext":{},"annotation-xml":{"encoding":true},"col":{},"table":{},"b":{},"br":{},"font":{"color":true}}"#;

fuzz_target!(|data: &[u8]| {
    let Some((&pick, input)) = data.split_first() else {
        return;
    };
    let custom = pick % 2 == 1;
    let clean = if custom {
        wp_kses_json(input, LIST, b"example.com")
    } else {
        wp_kses_post(input, b"example.com")
    };
    let mut p = TagProcessor::new(&clean);
    // Open foreign elements: the sanitizer keeps only well formed foreign content.
    let mut foreign = 0usize;
    while p.next_token() {
        let Some(tag) = p
            .get_tag()
            .filter(|_| p.get_token_type().as_deref() == Some(b"#tag"))
        else {
            continue;
        };
        let name = tag.to_ascii_lowercase();
        if custom {
            let quoted = [&b"\""[..], &name, b"\":"].concat();
            assert!(
                LIST.windows(quoted.len()).any(|w| w == quoted.as_slice()),
                "{name:?} in {clean:?}"
            );
        } else {
            assert!(
                !FORBIDDEN.contains(&name.as_slice()),
                "{name:?} in {clean:?}"
            );
        }
        let handlers = p.get_attribute_names_with_prefix(b"on").unwrap_or_default();
        assert!(handlers.is_empty(), "{handlers:?} in {clean:?}");
        // Foreign content is read as a browser reads it.
        let closer = p.is_tag_closer();
        if p.get_namespace() == Namespace::Html {
            match name.as_slice() {
                b"svg" if !closer => p.change_parsing_namespace(Namespace::Svg),
                b"math" if !closer => p.change_parsing_namespace(Namespace::Math),
                _ => continue,
            }
        }
        if closer {
            foreign = foreign.saturating_sub(1);
        } else if !p.has_self_closing_flag() {
            foreign += 1;
        }
        if foreign == 0 {
            p.change_parsing_namespace(Namespace::Html);
        }
    }
});
