// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::unhex;

use crate::fixture::DefaultInstall;
use crate::site::Request;
use crate::template::Renderer;
use crate::theme::twentytwentyfive;

/// Every case of `reference/icon/golden.sh`, each core icon among them.
#[test]
fn matches_php() {
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let golden = include_str!("../../../tests/golden/icon.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let (markup, php) = line.split_once('\t').unwrap();
        let (markup, php) = (unhex(markup), unhex(php));
        let ours = Renderer::new(&theme, &site, &request).render(&markup);
        if ours != php {
            failures.push(format!(
                "{}\n  php:  {}\n  ours: {}",
                String::from_utf8_lossy(&markup),
                String::from_utf8_lossy(&php),
                String::from_utf8_lossy(&ours)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(golden.lines().count(), 160);
}

/// The SVG's own style comes first, trimmed of spaces and trailing
/// semicolons, and the block's styles follow it.
#[test]
fn styles_merge_after_the_svg_own() {
    use super::merge_style;
    assert_eq!(
        merge_style(b"fill: none", b"color:red;"),
        b"fill: none; color:red;"
    );
    assert_eq!(
        merge_style(b" fill: none;; ", b"rotate: 9deg;"),
        b"fill: none; rotate: 9deg;"
    );
    assert_eq!(merge_style(b"", b"color:red;"), b"color:red;");
    assert_eq!(merge_style(b" ;; ", b"color:red;"), b"color:red;");
}

/// An SVG with no `style` attribute has no style of its own to keep.
#[test]
fn an_svg_without_style_has_none_of_its_own() {
    let mut tags = hyscribe_html::TagProcessor::new(&b"<svg></svg>"[..]);
    tags.next_tag(Some(b"SVG"), None);
    assert!(super::style_of(&mut tags).is_empty());
}
