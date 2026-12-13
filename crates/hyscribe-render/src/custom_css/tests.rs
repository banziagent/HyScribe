// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_phpser::{json_decode, json_encode};
use hyscribe_testkit::unhex;

use super::*;
use crate::registry::block_type;
use crate::theme::twentytwentyfive;

/// Every case of `reference/custom-css/golden.sh`: the `render_block_data`
/// filter's class name and inline style, then the `render_block` filter.
#[test]
fn matches_php() {
    let global = twentytwentyfive().global;
    let golden = include_str!("../../tests/golden/custom-css.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let mut fields = line.split('\t').map(unhex);
        let (parsed, content, php_class, php_html, php_after) = (
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
        );
        let mut parsed = json_decode(&parsed).unwrap();
        let name = String::from_utf8(parsed.get_str("blockName").unwrap().to_php_string()).unwrap();
        let generated = generate(&parsed, block_type(&name), &global);
        let mut attrs = match parsed.get_str("attrs") {
            Some(Value::Array(attrs)) => attrs.clone(),
            _ => Vec::new(),
        };
        if let Some(generated) = &generated {
            add_class_name(&mut attrs, &generated.class);
        }
        let class = attrs
            .iter()
            .find(|(k, _)| *k == Key::String(b"className".to_vec()));
        let class_json = class.map_or(b"null".to_vec(), |(_, v)| json_encode(v).unwrap());
        let html = render_class(content.clone(), class.map(|(_, v)| v));
        let after = generated.as_ref().map_or(b"false".to_vec(), |g| {
            json_encode(&Value::Array(vec![(
                Key::Int(0),
                Value::String(g.css.clone().into_bytes()),
            )]))
            .unwrap()
        });
        // The empty `attrs` keeps its list shape in the golden's JSON.
        let _ = &mut parsed;
        if class_json != php_class || html != php_html || after != php_after {
            failures.push(format!(
                "{}\n  php:  {} | {} | {}\n  ours: {} | {} | {}",
                String::from_utf8_lossy(&unhex(line.split('\t').next().unwrap())),
                String::from_utf8_lossy(&php_class),
                String::from_utf8_lossy(&php_html),
                String::from_utf8_lossy(&php_after),
                String::from_utf8_lossy(&class_json),
                String::from_utf8_lossy(&html),
                String::from_utf8_lossy(&after),
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures[..failures.len().min(6)].join("\n")
    );
    assert!(golden.lines().count() > 100);
}

#[test]
fn markup_in_custom_css_is_refused() {
    assert!(has_tag(b"a</b>"));
    assert!(has_tag(b"<b"));
    assert!(!has_tag(b"a < b"));
    assert!(!has_tag(b"<"));
    assert!(!has_tag(b"</ "));
}

/// A rule that leaves nothing after nesting adds nothing beside the others.
#[test]
fn an_entry_without_rules_is_left_out() {
    let entry = |css| Entry {
        css,
        pseudo: None,
        media_query: None,
    };
    let processed = process(&[entry(b"&"), entry(b"color: red"), entry(b"0")], ".x");
    assert_eq!(processed, ":root :where(.x){color: red}");
}

/// Two blocks with the same custom CSS add its stylesheet once.
#[test]
fn the_same_custom_css_is_added_once() {
    use crate::fixture::DefaultInstall;
    use crate::site::Request;
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let block =
        r#"<!-- wp:paragraph {"style":{"css":"color: red"}} --><p>a</p><!-- /wp:paragraph -->"#;
    let mut renderer = Renderer::new(&theme, &site, &request);
    renderer.render(format!("{block}{block}").as_bytes());
    assert_eq!(renderer.assets.custom_css.len(), 1);
}
