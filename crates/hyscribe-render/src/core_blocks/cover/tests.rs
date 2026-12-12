// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::unhex;
use sha2::{Digest, Sha256};

use crate::embed::tests::Embeds;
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

/// Every case of `reference/cover/golden.sh`'s embedded video backgrounds,
/// fetched from the test site.
#[test]
fn embedded_backgrounds_match_php() {
    let theme = twentytwentyfive();
    let golden = include_str!("../../../tests/golden/cover-embed.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, markup, html] = fields.as_slice() else {
            panic!("{line}");
        };
        let (markup, html) = (unhex(markup), unhex(html));
        let site = Embeds::new();
        let request = Request::default();
        let mut renderer = Renderer::new(&theme, &site, &request);
        let ours = renderer.render(&markup);
        if ours != html {
            failures.push(format!(
                "{name}\n  php:  {}\n  ours: {}",
                String::from_utf8_lossy(&html),
                String::from_utf8_lossy(&ours)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures[..failures.len().min(3)].join("\n")
    );
    assert_eq!(golden.lines().count(), 43);
}

/// A cover with an embedded video at `url`, its figure as the editor saves it.
fn embed_cover(url: &str) -> Vec<u8> {
    format!(
        "<!-- wp:cover {{\"backgroundType\":\"embed-video\",\"url\":\"{url}\"}} --><div class=\"wp-block-cover\"><figure class=\"wp-block-embed\"><div class=\"wp-block-embed__wrapper\">\n{url}\n</div></figure></div><!-- /wp:cover -->"
    )
    .into_bytes()
}

/// The embedded background goes through the oEmbed fetch only, so a URL
/// to a private or unlisted address is never requested, and the saved
/// content stays as it is.
#[test]
fn private_addresses_are_never_fetched() {
    let theme = twentytwentyfive();
    let request = Request::default();
    for url in [
        "http://127.0.0.1/v",
        "http://192.168.1.10/oembed/cover-yt.html",
        "http://169.254.169.254/latest/meta-data/",
        "http://localhost:8080/x",
        "http://[::1]/x",
        "http://10.0.0.1/x",
    ] {
        let site = Embeds::new();
        let mut renderer = Renderer::new(&theme, &site, &request);
        let markup = embed_cover(url);
        let ours = String::from_utf8(renderer.render(&markup)).unwrap();
        assert!(ours.contains("wp-block-embed"), "{url}");
        assert!(!ours.contains("embed-background"), "{url}");
        assert!(site.asked.borrow().is_empty(), "{url} was fetched");
    }
}

/// A host the site allows is fetched, and with outbound requests off the
/// content stays as saved, as PHP leaves it when the fetch fails.
#[test]
fn outbound_off_keeps_the_saved_content() {
    let theme = twentytwentyfive();
    let request = Request::default();
    let markup = embed_cover("http://pages.test:8080/oembed/cover-yt.html");
    let site = Embeds::new();
    let mut renderer = Renderer::new(&theme, &site, &request);
    let on = renderer.render(&markup);
    assert!(String::from_utf8_lossy(&on).contains("embed-background"));
    assert!(!site.asked.borrow().is_empty());
    let mut site = Embeds::new();
    site.fetches = false;
    let mut renderer = Renderer::new(&theme, &site, &request);
    let off = String::from_utf8(renderer.render(&markup)).unwrap();
    assert!(off.contains("wp-block-embed") && !off.contains("embed-background"));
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

/// `http_build_query()` drops nulls and empty arrays, nests the rest.
#[test]
fn query_building_skips_empty_values() {
    use hyscribe_phpser::{Key, Value};
    let key = |name: &str| Key::String(name.as_bytes().to_vec());
    let data = vec![
        (key("a"), Value::Null),
        (key("b"), Value::Array(Vec::new())),
        (
            key("c"),
            Value::Array(vec![(Key::Int(0), Value::String(b"x y".to_vec()))]),
        ),
        (key("d"), Value::String(b"1".to_vec())),
    ];
    assert_eq!(super::http_build_query(&data, b""), b"c%5B0%5D=x+y&d=1");
}

/// The figure the background replaces: the first with the class, whole.
#[test]
fn the_embed_figure_is_found_as_the_pattern_finds_it() {
    let at = |text: &str| super::embed_figure(text.as_bytes());
    assert_eq!(
        at("<figure class=\"wp-block-embed\">a</figure>b"),
        Some((0, 41))
    );
    assert_eq!(at("<figure>x</figure>"), None);
    // The opening tag ends at the first `>`, here the closing tag's.
    assert_eq!(at("<figure class=\"wp-block-embed\" a</figure>"), None);
    assert_eq!(at("<figure class=\"wp-block-embed"), None);
    assert_eq!(at("<figure class=\"wp-block-embeds\">a</figure>"), None);
    assert_eq!(at("<figure class=\"xwp-block-embed\">a</figure>"), None);
    assert_eq!(
        at("<figure class=\"wp-block-embeds wp-block-embed\">a</figure>"),
        Some((0, 57))
    );
    assert_eq!(at("<figure class=\"wp-block-embed\">no close"), None);
    // The class has to be in the opening tag, not after it.
    assert_eq!(at("<figure x>wp-block-embed</figure>"), None);
    assert_eq!(
        at("<figure x>a</figure><figure class=\"wp-block-embed\">b</figure>"),
        Some((20, 61))
    );
    assert_eq!(
        at("<figure class=\"a\">x</figure><FIGURE\tCLASS=wp-block-embed>y</FIGURE>"),
        Some((28, 67))
    );
}

/// A source with no host keeps its own and has no reduced motion source.
#[test]
fn a_source_without_a_host_is_left_alone() {
    assert_eq!(
        super::background_sources(b"/embed/relative"),
        (b"/embed/relative".to_vec(), None)
    );
}

/// With a cache on the site an embed is fetched once and, when it failed,
/// is not asked for again; with none every render fetches.
#[test]
fn a_fetched_embed_is_kept() {
    let theme = twentytwentyfive();
    let request = Request::default();
    let render = |site: &Embeds, url: &str| {
        let mut renderer = Renderer::new(&theme, site, &request);
        String::from_utf8(renderer.render(&embed_cover(url))).unwrap()
    };
    let url = "http://pages.test:8080/oembed/cover-yt.html";
    let mut site = Embeds::new();
    site.cached = true;
    let first = render(&site, url);
    let asked = site.asked.borrow().len();
    assert!(first.contains("embed-background") && asked > 0);
    assert_eq!(render(&site, url), first);
    assert_eq!(site.asked.borrow().len(), asked);
    // Not the same embed once the site or the address is another.
    let other = render(&site, "http://pages.test:8080/oembed/cover-vimeo.html");
    assert_ne!(other, first);
    assert!(site.asked.borrow().len() > asked);
    // A failure is kept too.
    let missing = "http://pages.test:8080/oembed/no-such-page.html";
    render(&site, missing);
    let asked = site.asked.borrow().len();
    assert!(asked > 0);
    render(&site, missing);
    assert_eq!(site.asked.borrow().len(), asked);
    // With no cache every render fetches.
    let site = Embeds::new();
    render(&site, url);
    let once = site.asked.borrow().len();
    render(&site, url);
    assert_eq!(site.asked.borrow().len(), 2 * once);
}
