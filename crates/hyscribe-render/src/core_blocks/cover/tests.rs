// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::unhex;
use sha2::{Digest, Sha256};

use crate::fixture::ThemeTestData;
use crate::site::Request;
use crate::template::Renderer;
use crate::theme::twentytwentyfive;

/// Every case of `reference/cover/golden.sh`, by hash: the
/// fixture's content is not ours to commit.
#[test]
fn matches_php() {
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = ThemeTestData {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let golden = include_str!("../../../tests/golden/cover.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let markup = unhex(fields[1]);
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.context.post_id = Some(fields[0].parse().unwrap());
        let ours = renderer.render(&markup);
        let hash: String = Sha256::digest(&ours)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if hash != fields[2] {
            // Only names and hashes: the fixture's content must not reach logs; `RAW=1`
            // on the golden script shows PHP's HTML locally.
            failures.push(format!(
                "{} {}: ours {hash}",
                fields[0],
                String::from_utf8_lossy(&markup)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures[..failures.len().min(8)].join("\n")
    );
    assert_eq!(golden.lines().count(), 184);
}

/// The inner container search is linear: a megabyte of `<div ` takes no time.
#[test]
fn inner_container_is_linear() {
    let content = b"<div ".repeat(200_000);
    let started = std::time::Instant::now();
    assert_eq!(super::inner_container(&content), None);
    let found = [&content[..], b"x wp-block-cover__inner-container\">"].concat();
    assert_eq!(super::inner_container(&found), Some(0));
    assert!(started.elapsed().as_secs() < 10, "{:?}", started.elapsed());
    // A word byte after `<div` is not a `<div` tag, wherever it starts.
    let longer = b"ab<divx  wp-block-cover__inner-container\">";
    assert_eq!(super::inner_container(longer), None);
    // A tag that never closes is no match, though a `>` comes before it.
    let open = b"><div a wp-block-cover__inner-container\" x";
    assert_eq!(super::inner_container(open), None);
}

/// A video background, uploaded or embedded, enqueues the view module.
#[test]
fn video_backgrounds_enqueue_the_view() {
    use crate::fixture::DefaultInstall;
    let theme = crate::theme::twentytwentyfive();
    let request = crate::site::Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    for (attributes, modules) in [
        (
            r#"{"backgroundType":"video"}"#,
            vec!["@wordpress/block-library/cover/view"],
        ),
        (
            r#"{"backgroundType":"embed-video","url":"https://example.test/v"}"#,
            vec!["@wordpress/block-library/cover/view"],
        ),
        (r#"{"backgroundType":"image"}"#, vec![]),
        ("{}", vec![]),
    ] {
        let markup = format!(
            "<!-- wp:cover {attributes} --><div class=\"wp-block-cover\"></div><!-- /wp:cover -->"
        );
        let mut renderer = crate::template::Renderer::new(&theme, &site, &request);
        renderer.render(markup.as_bytes());
        assert_eq!(renderer.assets.modules, modules, "{attributes}");
    }
}
