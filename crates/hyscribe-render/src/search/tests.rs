// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::unhex;

use crate::fixture::DefaultInstall;
use crate::site::Request;
use crate::template::Renderer;
use crate::theme::twentytwentyfive;

/// Every case of `reference/search/golden.sh`.
#[test]
fn matches_php() {
    let theme = twentytwentyfive();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let golden = include_str!("../../tests/golden/search.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let (markup, counter, query, php) = (
            unhex(fields[0]),
            fields[1],
            unhex(fields[2]),
            unhex(fields[3]),
        );
        let request = Request {
            search: (!query.is_empty()).then(|| query.clone()),
            search_query: query,
            ..Request::default()
        };
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.unique_id = counter.parse().unwrap();
        let ours = renderer.render(&markup);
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
        failures[..failures.len().min(4)].join("\n")
    );
    assert!(golden.lines().count() > 80);
}

/// Every case of `reference/ipsum/golden.sh`'s search: the Search block with
/// and without an ARIA label, under Ipsum, whose `block_type_metadata` filter
/// turns the support on, and under Twenty Twenty-Five, which has none.
#[test]
fn the_aria_label_follows_the_theme() {
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let golden = include_str!("../../tests/golden/ipsum-search.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let (slug, counter, markup, php) =
            (fields[0], fields[1], unhex(fields[2]), unhex(fields[3]));
        let theme = crate::theme::load(slug, None);
        let request = Request::default();
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.unique_id = counter.parse().unwrap();
        let ours = renderer.render(&markup);
        if ours != php {
            failures.push(format!(
                "{slug} {}\n  php:  {}\n  ours: {}",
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
    assert_eq!(golden.lines().count(), 16);
}

/// A shadow or gradient that the style engine's CSS filter leaves nothing of
/// adds no style.
#[test]
fn a_shadow_or_gradient_that_filters_to_nothing_adds_no_style() {
    let theme = twentytwentyfive();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let request = Request::default();
    for attrs in [
        r#"{"style":{"shadow":"a=b"}}"#,
        r#"{"style":{"background":{"gradient":"a=b"}}}"#,
    ] {
        let markup = format!("<!-- wp:search {attrs} /-->");
        let html = Renderer::new(&theme, &site, &request).render(markup.as_bytes());
        let html = String::from_utf8(html).unwrap();
        assert!(html.contains("wp-block-search"), "{html}");
        assert!(!html.contains("a=b") && !html.contains("shadow"), "{html}");
        // As PHP 7.2 prints it: the gradient still marks the button.
        let marked = html.contains("wp-block-search__button has-background wp-element-button");
        assert_eq!(marked, attrs.contains("gradient"), "{html}");
    }
}
