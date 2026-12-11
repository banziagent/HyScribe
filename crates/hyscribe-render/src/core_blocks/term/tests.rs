// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_model::Term;
use hyscribe_testkit::unhex;

use crate::fixture::DefaultInstall;
use crate::site::{Archive, Request, Taxonomy};
use crate::template::Renderer;
use crate::theme::twentytwentyfive;

/// Every case of `reference/term-blocks/golden.sh`, in order: on the category
/// archive the term carries the given name and count; elsewhere there is
/// no term.
#[test]
fn matches_php() {
    let theme = twentytwentyfive();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let golden = include_str!("../../../tests/golden/term-blocks.tsv");
    let mut failures = Vec::new();
    // The `wp-elements-` classes PHP has given so far.
    let mut elements = 0;
    for line in golden.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let term = Term {
            id: 1,
            name: unhex(fields[1]),
            slug: b"uncategorized".to_vec(),
            count: fields[2].parse().unwrap(),
            ..Term::default()
        };
        let request = Request {
            archive: (unhex(fields[0]) == b"cat=1")
                .then_some(Archive::Term(Taxonomy::Category, Some(term))),
            ..Request::default()
        };
        let markup = unhex(fields[3]);
        let mut renderer = Renderer::new(&theme, &site, &request);
        renderer.elements_id = elements;
        let ours = renderer.render(&markup);
        let php = unhex(fields[4]);
        elements += u64::from(crate::formatting::contains(&php, b"wp-elements-"));
        if ours != php {
            failures.push(format!(
                "{} {}\n  php:  {}\n  ours: {}",
                String::from_utf8_lossy(&unhex(fields[0])),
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
    assert_eq!(golden.lines().count(), 117);
}

/// The term description block prints the description through the display
/// filters (texturize, characters, paragraphs) and nothing when it is empty.
#[test]
fn the_term_description_goes_through_the_display_filters() {
    let theme = twentytwentyfive();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let render = |description: &[u8]| {
        let term = Term {
            id: 1,
            name: b"Cats".to_vec(),
            slug: b"cats".to_vec(),
            description: description.to_vec(),
            ..Term::default()
        };
        let request = Request {
            archive: Some(Archive::Term(Taxonomy::Category, Some(term))),
            ..Request::default()
        };
        let html = Renderer::new(&theme, &site, &request).render(b"<!-- wp:term-description /-->");
        String::from_utf8(html).unwrap()
    };
    assert_eq!(
        render(b"A \"quoted\" <b>line</b>\n\nSecond"),
        "<div class=\"wp-block-term-description\"><p>A &#8220;quoted&#8221; <b>line</b></p>\n<p>Second</p>\n</div>"
    );
    assert_eq!(render(b""), "");
}
