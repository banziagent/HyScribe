// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::unhex;

use crate::fixture::{DefaultInstall, ThemeTestData};
use crate::layout::stylesheet;
use crate::site::{Request, Site};
use crate::template::Renderer;
use crate::theme::twentytwentyfive;

/// Every case of `reference/gallery/golden.sh`: the block and the block
/// supports stylesheet it leaves, for a theme that does and one that does
/// not support `disable-layout-styles`.
#[test]
fn matches_php() {
    let golden = include_str!("../../tests/golden/gallery.tsv");
    let disabled = include_str!("../../tests/golden/gallery-disabled.tsv");
    assert_eq!(compare(golden, false), Vec::<String>::new());
    assert_eq!(compare(disabled, true), Vec::<String>::new());
    assert_eq!(golden.lines().count(), 152);
    assert_eq!(disabled.lines().count(), 152);
}

/// A site whose theme supports `disable-layout-styles` or not.
struct Themed {
    install: DefaultInstall,
    supports: bool,
}

impl Site for Themed {
    fn option(&self, name: &str) -> Option<Vec<u8>> {
        self.install.option(name)
    }

    fn home_url(&self) -> Vec<u8> {
        self.install.home_url()
    }

    fn post(&self, id: u64) -> Option<hyscribe_model::Post> {
        self.install.post(id)
    }

    fn post_terms(&self, post_id: u64, taxonomy: &str) -> Vec<hyscribe_model::Term> {
        self.install.post_terms(post_id, taxonomy)
    }

    fn post_meta(&self, post_id: u64, key: &str) -> Option<Vec<u8>> {
        self.install.post_meta(post_id, key)
    }

    fn query(&self, query: &hyscribe_model::PostQuery) -> Vec<hyscribe_model::Post> {
        self.install.query(query)
    }

    fn theme_supports(&self, feature: &str) -> bool {
        self.supports && feature == "disable-layout-styles"
    }
}

/// The cases of `golden` that differ, as messages.
fn compare(golden: &str, supports: bool) -> Vec<String> {
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = Themed {
        install: DefaultInstall {
            home: b"http://127.0.0.1:8081".to_vec(),
        },
        supports,
    };
    let mut failures = Vec::new();
    for line in golden.lines() {
        let (counter, rest) = line.split_once('\t').unwrap();
        let fields: Vec<Vec<u8>> = rest.split('\t').map(unhex).collect();
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.unique_id = counter.parse().unwrap();
        let html = renderer.render(&fields[0]);
        let css = stylesheet(&renderer.assets.rules);
        if html != fields[1] || css.as_bytes() != fields[2] {
            failures.push(format!(
                "{}\n  php:  {}\n  ours: {}\n  php css:  {}\n  our css:  {css}",
                String::from_utf8_lossy(&fields[0]),
                String::from_utf8_lossy(&fields[1]),
                String::from_utf8_lossy(&html),
                String::from_utf8_lossy(&fields[2]),
            ));
        }
    }
    failures.truncate(4);
    failures
}

/// Only images get a `data-id`, and only from attributes that parsed.
#[test]
fn data_ids_for_images_only() {
    let mut blocks = crate::blocks::parse_blocks(br#"<!-- wp:paragraph {"id":5} /-->"#);
    // An image whose attributes were not valid JSON.
    blocks.push(crate::blocks::Block {
        name: Some("core/image".into()),
        attrs: None,
        inner_blocks: Vec::new(),
        inner_html: Vec::new(),
        inner_content: Vec::new(),
    });
    let before = blocks.clone();
    blocks.iter_mut().for_each(super::data_id);
    assert_eq!(blocks, before);
}

/// Viewport gaps, the rules PHP stores for the gallery itself; the golden
/// leaves these cases out, as the layout support's own viewport rules are
/// not ported.
#[test]
fn viewport_gaps_like_php() {
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let image = r#"<!-- wp:image {"id":5} --><figure class="wp-block-image"><img src="a.jpg" alt="" class="wp-image-5"/></figure><!-- /wp:image -->"#;
    let mobile = "@media (width <= 480px){.wp-block-gallery.wp-block-gallery-1{--wp--style--unstable-gallery-gap:";
    let tablet = "@media (480px < width <= 782px){.wp-block-gallery.wp-block-gallery-1{--wp--style--unstable-gallery-gap:";
    for (style, expected) in [
        (
            r#"{"@mobile":{"spacing":{"blockGap":"2px"}}}"#,
            vec![format!("{mobile}2px;}}}}")],
        ),
        (
            r#"{"@tablet":{"spacing":{"blockGap":{"left":"3px"}}},"spacing":{"blockGap":"1em"}}"#,
            vec![format!("{tablet}3px;}}}}")],
        ),
        (
            r#"{"@mobile":{"spacing":{"blockGap":null}},"@tablet":{"spacing":{"blockGap":"0"}}}"#,
            vec![format!("{tablet}0px;}}}}")],
        ),
        (r#"{"@mobile":{"spacing":"x"},"@tablet":"y"}"#, vec![]),
        (r#"{"@mobile":{"spacing":{"padding":"1px"}}}"#, vec![]),
    ] {
        let markup = format!(
            r#"<!-- wp:gallery {{"style":{style}}} --><figure class="wp-block-gallery has-nested-images">{image}</figure><!-- /wp:gallery -->"#
        );
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.render(markup.as_bytes());
        let css = stylesheet(&renderer.assets.rules);
        let found: Vec<String> = css
            .split("@media")
            .skip(1)
            .map(|rule| format!("@media{}", rule.split_inclusive("}}").next().unwrap()))
            .filter(|rule| rule.contains(".wp-block-gallery.wp-block-gallery-1"))
            .collect();
        assert_eq!(found, expected, "{style}");
    }
}

/// A viewport gap from the site's global styles applies where the block
/// sets no gap of its own.
#[test]
fn global_viewport_gaps() {
    let user = br#"{"version":3,"isGlobalStylesUserThemeJSON":true,"styles":{"blocks":{"core/gallery":{"@mobile":{"spacing":{"blockGap":"4px"}}}}}}"#;
    let theme = crate::theme::twentytwentyfive_with(user, &[]);
    let request = Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let mut renderer = Renderer::new(&theme, &site, &request);
    renderer.render(
        br#"<!-- wp:gallery --><figure class="wp-block-gallery"></figure><!-- /wp:gallery -->"#,
    );
    let css = stylesheet(&renderer.assets.rules);
    assert!(css.contains("@media (width <= 480px){.wp-block-gallery.wp-block-gallery-1{--wp--style--unstable-gallery-gap:4px;}}"), "{css}");
}

/// The Theme Test Data with `WP_Query`'s answer for the attachments of a
/// post, which the fixture's own query does not give: `inherit` status,
/// `image/%` types, newest or by title.
struct Attachments {
    base: ThemeTestData,
}

impl Site for Attachments {
    fn option(&self, name: &str) -> Option<Vec<u8>> {
        self.base.option(name)
    }

    fn home_url(&self) -> Vec<u8> {
        self.base.home_url()
    }

    fn post(&self, id: u64) -> Option<hyscribe_model::Post> {
        self.base.post(id)
    }

    fn post_terms(&self, post_id: u64, taxonomy: &str) -> Vec<hyscribe_model::Term> {
        self.base.post_terms(post_id, taxonomy)
    }

    fn post_meta(&self, post_id: u64, key: &str) -> Option<Vec<u8>> {
        self.base.post_meta(post_id, key)
    }

    fn query(&self, query: &hyscribe_model::PostQuery) -> Vec<hyscribe_model::Post> {
        use hyscribe_model::OrderBy;
        assert_eq!(query.mime_types, ["image/%"]);
        assert_eq!(query.post_types, ["attachment"]);
        assert_eq!(query.limit, 100);
        assert_eq!(query.statuses.len(), 1);
        assert_eq!(query.statuses[0].status, "inherit");
        let mut found: Vec<_> = self
            .base
            .posts()
            .into_iter()
            .filter(|post| post.post_type == "attachment" && post.status == "inherit")
            .filter(|post| post.mime_type.starts_with("image/"))
            .filter(|post| query.parents.contains(&post.parent))
            .collect();
        let [(column, ascending)] = query.order[..] else {
            panic!("{:?}", query.order);
        };
        found.sort_by(|a, b| {
            // MariaDB's sort with a limit leaves ties in an order of its own:
            // the later id first for dates, the earlier for titles.
            let (by, tie) = match column {
                OrderBy::Title => (
                    a.title
                        .to_ascii_lowercase()
                        .cmp(&b.title.to_ascii_lowercase()),
                    a.id.cmp(&b.id),
                ),
                OrderBy::Date => (a.date.cmp(&b.date), b.id.cmp(&a.id)),
                other => panic!("{other:?}"),
            };
            (if ascending { by } else { by.reverse() }).then(tie)
        });
        found
    }
}

/// The figures of `html` in the order of their text, which makes a
/// `randomOrder` gallery's answer repeatable.
fn sorted_figures(html: &[u8]) -> Vec<u8> {
    let spans: Vec<(usize, usize)> =
        crate::figure::Figures::new(html, b"wp-block-image", false).collect();
    let mut images: Vec<&[u8]> = spans
        .iter()
        .map(|&(start, end)| &html[start..end])
        .collect();
    images.sort();
    let mut out = Vec::new();
    let mut from = 0;
    for (&(start, end), image) in spans.iter().zip(images) {
        out.extend_from_slice(&html[from..start]);
        out.extend_from_slice(image);
        from = end;
    }
    out.extend_from_slice(&html[from..]);
    out
}

/// Every case of `reference/gallery/golden.sh` with `DYNAMIC` set: the
/// galleries of `dynamicContent` and `randomOrder` over the Theme Test Data,
/// the order of a shuffled one aside.
#[test]
fn dynamic_galleries_match_php() {
    let theme = twentytwentyfive();
    let site = Attachments {
        base: ThemeTestData {
            home: b"http://127.0.0.1:8081".to_vec(),
        },
    };
    let golden = include_str!("../../tests/golden/gallery-dynamic.tsv");
    let mut failures = Vec::new();
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, post, counter, markup, html, css] = fields.as_slice() else {
            panic!("{line}");
        };
        let post: u64 = post.parse().unwrap();
        let request = Request {
            post: (post != 0).then_some(post),
            ..Request::default()
        };
        let (markup, mut html) = (unhex(markup), unhex(html));
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.unique_id = counter.parse().unwrap();
        let mut ours = crate::lightbox::tests::mask(&[&renderer.render(&markup)]).remove(0);
        if name.starts_with("random-") {
            html = sorted_figures(&html);
            ours = sorted_figures(&ours);
        }
        let css = (unhex(css), stylesheet(&renderer.assets.rules));
        if ours != html || css.0 != css.1.as_bytes() {
            failures.push(format!(
                "{name}\n  php:  {}\n  ours: {}\n  php css:  {}\n  our css:  {}",
                String::from_utf8_lossy(&html),
                String::from_utf8_lossy(&ours),
                String::from_utf8_lossy(&css.0),
                css.1,
            ));
        }
    }
    assert_eq!(
        failures
            .iter()
            .map(|f| f.lines().next().unwrap())
            .collect::<Vec<_>>(),
        Vec::<&str>::new(),
        "{}",
        failures
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(golden.lines().count(), 190);
}

/// The shuffle moves the figures of images and nothing around them, and
/// draws each place's partner from the places up to it, last to second.
#[test]
fn the_shuffle_moves_only_the_figures() {
    let figure = |text: &str| format!("<figure class=\"wp-block-image\">{text}</figure>");
    let page = |a: &str, b: &str, c: &str| {
        format!(
            "<figure class=\"wp-block-gallery\">{}x{}{}<figcaption>c</figcaption></figure>",
            figure(a),
            figure(b),
            figure(c)
        )
    };
    let html = page("A", "B", "C");
    let mut drawn = Vec::new();
    // Each draw is the last place, so nothing moves.
    let same = super::dynamic::shuffle_images(html.as_bytes(), |n| {
        drawn.push(n);
        n - 1
    });
    assert_eq!(drawn, [3, 2]);
    assert_eq!(same, html.as_bytes());
    // The first place every time: [A, B, C] becomes [C, B, A], then [B, C, A].
    let moved = super::dynamic::shuffle_images(html.as_bytes(), |_| 0);
    assert_eq!(String::from_utf8(moved).unwrap(), page("B", "C", "A"));
    // No figures and one figure are left as they are.
    for text in ["", "<p>a</p>", &figure("A")] {
        assert_eq!(
            super::dynamic::shuffle_images(text.as_bytes(), |_| 0),
            text.as_bytes()
        );
    }
}

/// The draw is under its limit and reaches every place.
#[test]
fn the_draw_covers_every_place() {
    for n in 1..=5 {
        let mut seen = [false; 5];
        for _ in 0..200 {
            let drawn = super::dynamic::random_below(n);
            assert!(drawn < n);
            seen[drawn] = true;
        }
        assert_eq!(seen.iter().filter(|s| **s).count(), n);
    }
}

/// A shuffled gallery of many images comes out in different orders.
#[test]
fn a_random_gallery_is_shuffled() {
    let theme = twentytwentyfive();
    let site = Attachments {
        base: ThemeTestData {
            home: b"http://127.0.0.1:8081".to_vec(),
        },
    };
    let request = Request {
        post: Some(555),
        ..Request::default()
    };
    let markup = br#"<!-- wp:gallery {"randomOrder":true,"dynamicContent":{"source":"core/attached-media"}} --><!-- /wp:gallery -->"#;
    let renders: Vec<Vec<u8>> = (0..3)
        .map(|_| Renderer::new(&theme, &site, &request).render(markup))
        .collect();
    assert!(renders[0] != renders[1] || renders[1] != renders[2]);
    assert_eq!(
        sorted_figures(&renders[0]).len(),
        sorted_figures(&renders[1]).len()
    );
}

/// An attachment with no image file adds nothing to the gallery.
#[test]
fn an_attachment_without_an_image_is_left_out() {
    struct NoImage(crate::fixture::Fake);
    impl Site for NoImage {
        fn option(&self, name: &str) -> Option<Vec<u8>> {
            self.0.option(name)
        }
        fn home_url(&self) -> Vec<u8> {
            self.0.home_url()
        }
        fn post(&self, id: u64) -> Option<hyscribe_model::Post> {
            self.0.post(id)
        }
        fn post_terms(&self, post_id: u64, taxonomy: &str) -> Vec<hyscribe_model::Term> {
            self.0.post_terms(post_id, taxonomy)
        }
        fn post_meta(&self, post_id: u64, key: &str) -> Option<Vec<u8>> {
            self.0.post_meta(post_id, key)
        }
        fn query(&self, _: &hyscribe_model::PostQuery) -> Vec<hyscribe_model::Post> {
            self.0.posts.clone()
        }
    }
    let mut fake = crate::fixture::site(Vec::new());
    fake.posts = vec![crate::fixture::attachment(7, "image/png", "")];
    let site = NoImage(fake);
    let theme = twentytwentyfive();
    let request = Request {
        post: Some(1),
        ..Request::default()
    };
    let markup = br#"<!-- wp:gallery {"dynamicContent":{"source":"core/attached-media"}} --><figcaption>c</figcaption><!-- /wp:gallery -->"#;
    let html = String::from_utf8(Renderer::new(&theme, &site, &request).render(markup)).unwrap();
    assert!(
        html.contains("wp-block-gallery") && html.contains("<figcaption") && !html.contains("<img")
    );
}
