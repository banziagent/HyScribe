// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{BTreeMap, HashMap};

use hyscribe_testkit::unhex;

use super::super::tests::LegacyParser;
use super::super::{COMMENT, DATA, POST, USER_DESCRIPTION, wp_kses_legacy};
use super::*;
use crate::blocks::{parse_blocks, serialize_blocks};

/// Every case of `reference/kses-modes/golden.sh`, in both modes. The
/// legacy parser runs the block parser over its input, so a legacy case
/// may differ only where the block parser does (WordPress 7.2 rewrote it
/// over `WP_Block_Processor`; its port is separate).
#[test]
fn matches_php_in_both_modes() {
    let golden = include_str!("../../../tests/golden/kses-modes.tsv");
    let mut host = Vec::new();
    let mut lists: HashMap<String, AllowedHtml> = HashMap::new();
    let mut parser_differs: HashMap<Vec<u8>, bool> = HashMap::new();
    let mut failures = Vec::new();
    let mut seen = HashMap::new();
    let mut tolerated = 0;
    for line in golden.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        match fields[0] {
            "host" => host = unhex(fields[1]),
            "blocks" => {
                let input = unhex(fields[1]);
                let ours = serialize_blocks(&parse_blocks(&input));
                parser_differs.insert(input, ours != unhex(fields[2]));
            }
            "switch" => {
                let dispatch: std::sync::Arc<dyn hyscribe_model::hooks::Dispatch> =
                    std::sync::Arc::new(LegacyParser {
                        at: 20,
                        answer: hyscribe_phpser::json_decode(&unhex(fields[1])).unwrap(),
                        removes_core: false,
                    });
                let input = unhex(fields[2]);
                let ours = hyscribe_model::hooks::scoped(&dispatch, || {
                    super::super::wp_kses_post(&input, &host)
                });
                *seen.entry(("switch", "post")).or_insert(0) += 1;
                assert_eq!(
                    ours,
                    unhex(fields[3]),
                    "{}",
                    String::from_utf8_lossy(&unhex(fields[1]))
                );
            }
            "list" => {
                lists.insert(
                    fields[1].to_string(),
                    AllowedHtml::from_json(&unhex(fields[2])),
                );
            }
            _ => {
                let (mode, context) = (fields[1], fields[2]);
                let none = AllowedHtml(BTreeMap::new());
                let allowed = match context {
                    "post" => &*POST,
                    "data" => &*DATA,
                    "pre_comment_content" => &*COMMENT,
                    "pre_user_description" => &*USER_DESCRIPTION,
                    "strip" => &none,
                    name => &lists[name],
                };
                let input = unhex(fields[3]);
                let ours = if mode == "legacy" {
                    wp_kses_legacy(&input, allowed, &host)
                } else {
                    wp_sanitize_html_kses(&input, allowed, &host, 0, 0)
                };
                *seen.entry((mode, context)).or_insert(0) += 1;
                let php = unhex(fields[4]);
                if ours != php && mode == "legacy" && parser_differs[&input] {
                    tolerated += 1;
                } else if ours != php {
                    failures.push(format!(
                        "{mode} {context} {:?}\n  php:  {:?}\n  ours: {:?}",
                        String::from_utf8_lossy(&input),
                        String::from_utf8_lossy(&php),
                        String::from_utf8_lossy(&ours)
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures[..failures.len().min(40)].join("\n")
    );
    assert_eq!(seen.len(), 15);
    assert_eq!(seen[&("switch", "post")], 11);
    assert!(tolerated < 60, "{tolerated}");
}

/// Strings in block attributes are sanitized one level deeper each; past
/// the limit nothing is kept.
#[test]
fn block_attribute_recursion_stops_at_the_depth_limit() {
    assert_eq!(
        wp_sanitize_html_kses(b"<b>x</b>", &POST, b"", MAX_DEPTH, 0),
        b"<b>x</b>"
    );
    assert_eq!(
        wp_sanitize_html_kses(b"<b>x</b>", &POST, b"", MAX_DEPTH + 1, 0),
        b""
    );
    assert_eq!(
        wp_sanitize_html_kses(b"<b>x</b>", &POST, b"", 0, MAX_NESTING),
        b"<b>x</b>"
    );
    assert_eq!(
        wp_sanitize_html_kses(b"<b>x</b>", &POST, b"", 0, MAX_NESTING + 1),
        b""
    );
}

/// The arrays of one delimiter's attributes count from the nesting of the
/// string it sits in: here the string is in `MAX_NESTING - 2` arrays, so
/// the attributes and one array in them fit and a second does not.
#[test]
fn attribute_arrays_stop_at_the_nesting_limit() {
    let block = |inner: &str| format!(r#"<!-- wp:a {{"b":{inner}}} /-->"#);
    let around = MAX_NESTING - 2;
    let fits = block(r#"["x"]"#);
    assert_eq!(
        wp_sanitize_html_kses(fits.as_bytes(), &POST, b"", 0, around),
        fits.as_bytes()
    );
    assert_eq!(
        wp_sanitize_html_kses(block(r#"[["x"]]"#).as_bytes(), &POST, b"", 0, around),
        block("[[]]").as_bytes()
    );
}

/// What PHP 7.2 answers for an attribute name `set_attribute()` refuses,
/// and for a `<pre>` whose text starts with a reference that decodes to
/// nothing.
#[test]
fn refused_names_and_undecodable_references() {
    let allowed = AllowedHtml::from_json(br#"{"p":{"a\"b":true,"c":true},"pre":{}}"#);
    assert_eq!(
        wp_sanitize_html_kses(b"<p a\"b=1 c=2>x</p>", &allowed, b"", 0, 0),
        b"<p c=\"2\">x</p>"
    );
    assert_eq!(
        wp_sanitize_html_kses(
            b"<pre>&zzz\nx</pre><pre></pre>&bogus;\ny",
            &allowed,
            b"",
            0,
            0
        ),
        b"<pre>&amp;zzz\nx</pre><pre></pre>&amp;bogus;\ny"
    );
}

/// Each string in a block's attributes is sanitized one level deeper: a
/// string nested past the limit is emptied, where PHP would recurse on.
#[test]
fn nested_delimiters_stop_at_the_depth_limit() {
    let nested = |levels: usize| {
        let mut text = "<b>x</b>".to_owned();
        for _ in 0..levels {
            let json = text
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('-', "\\u002d")
                .replace('<', "\\u003c");
            text = format!("<!-- wp:a {{\"b\":\"{json}\"}} /-->");
        }
        wp_sanitize_html_kses(text.as_bytes(), &POST, b"", 0, 0)
    };
    assert!(nested(MAX_DEPTH).contains(&b'x'));
    assert!(!nested(MAX_DEPTH + 1).contains(&b'x'));
}
