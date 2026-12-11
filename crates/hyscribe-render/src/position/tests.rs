// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_phpser::json_decode;
use hyscribe_testkit::unhex;

use super::*;
use crate::layout::stylesheet;
use crate::registry::block_type;
use crate::theme::twentytwentyfive_with;

/// The theme with sticky positions allowed, as the oracle runs it.
fn sticky() -> hyscribe_theme_json::GlobalStyles {
    let user = br#"{"version":3,"isGlobalStylesUserThemeJSON":true,"settings":{"position":{"sticky":true,"fixed":false}}}"#;
    twentytwentyfive_with(user, &[]).global
}

/// `wp-container-<n>` as `wp-container-N`, the count being the oracle's.
fn normalized(text: &[u8]) -> String {
    let text = String::from_utf8_lossy(text).into_owned();
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("wp-container-") {
        let (head, tail) = rest.split_at(at + "wp-container-".len());
        out.push_str(head);
        out.push('N');
        rest = tail.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out + rest
}

fn run(name: &str, attributes: &Value, content: &[u8]) -> (Vec<u8>, String) {
    let Some(block_type) = block_type(name) else {
        return (content.to_vec(), String::new());
    };
    let (html, rules) = render(content.to_vec(), attributes, block_type, &sticky(), || {
        "wp-container-1".to_owned()
    });
    (html, stylesheet(&rules))
}

/// Every case of `reference/position/golden.sh`.
#[test]
fn matches_php() {
    let golden = include_str!("../../tests/golden/position.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let mut fields = line.split('\t').map(unhex);
        let (name, attrs, content, php, php_css) = (
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
        );
        let name = String::from_utf8(name).unwrap();
        let attributes = json_decode(&attrs).unwrap();
        let (html, css) = run(&name, &attributes, &content);
        if normalized(&html) != normalized(&php)
            || normalized(css.as_bytes()) != normalized(&php_css)
        {
            failures.push(format!(
                "{name} {}\n  php:  {}\n  ours: {}\n  php css:  {}\n  ours css: {css}",
                String::from_utf8_lossy(&attrs),
                String::from_utf8_lossy(&php),
                String::from_utf8_lossy(&html),
                String::from_utf8_lossy(&php_css)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(golden.lines().count() > 40);
}

#[test]
fn a_theme_without_sticky_support_prints_nothing() {
    let attributes =
        json_decode(br#"{"style":{"position":{"type":"sticky","top":"0px"}}}"#).unwrap();
    let block_type = block_type("core/group").unwrap();
    let user = br#"{"version":3,"isGlobalStylesUserThemeJSON":true,"settings":{"position":{"sticky":false}}}"#;
    let off = twentytwentyfive_with(user, &[]).global;
    let html = b"<div></div>".to_vec();
    let (out, rules) = render(html.clone(), &attributes, block_type, &off, || {
        "wp-container-1".to_owned()
    });
    assert_eq!((out, rules.len()), (html, 0));
}
