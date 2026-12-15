// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::{hs_admin_page, unhex};

use super::*;
use crate::tests::{BROWSER, Role, SITE, first_difference, request};

/// The rows of `reference/about/golden.sh`: role, request, status, location
/// and page.
pub(crate) fn rows() -> Vec<(&'static str, String, u16, String)> {
    let golden = include_str!("../../tests/golden/about.tsv");
    golden
        .lines()
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let role: &'static str = Box::leak(f[0].to_string().into_boxed_str());
            let page = String::from_utf8(unhex(f[4])).unwrap();
            (role, f[1].to_string(), f[2].parse().unwrap(), page)
        })
        .collect()
}

/// The tab a recorded file is.
fn tab_of(screen: &str) -> Option<Tab> {
    Some(match screen {
        "about" => Tab::About,
        "credits" => Tab::Credits,
        "freedoms" => Tab::Freedoms,
        "privacy" => Tab::Privacy,
        "contribute" => Tab::Contribute,
        _ => return None,
    })
}

/// The PHP oracle's `page` as hs-admin shows an About tab. The oracle's look
/// plugin names HyScribe wherever core says WordPress, release copy included;
/// the tabs keep WordPress's name for what is WordPress's own, so the
/// renaming is undone inside the tab. On `about` the screen also states
/// which WordPress it serves, shows no release badge, and makes no claim of
/// speed.
fn about_copy(page: &str, tab: Tab) -> String {
    let start = "<div class=\"wrap about__container\">";
    let end = "<div class=\"clear\"></div></div><!-- wpbody-content -->";
    let (head, rest) = page.split_once(start).unwrap();
    let (body, tail) = rest.split_once(end).unwrap();
    let mut body = body.replace("HyScribe", "WordPress");
    if tab == Tab::About {
        let welcome = "\t\t<div class=\"about__section\">\n\t\t\t<div class=\"column is-left-padding-zero is-right-padding-zero\">\n\t\t\t\t<h2>";
        let note = "\t\t<div class=\"about__section\">\n\t\t\t<div class=\"column is-left-padding-zero is-right-padding-zero\">\n\t\t\t\t<p class=\"is-subheading\">HyScribe serves WordPress 7.2. The release notes below are WordPress&#8217;s own.</p>\n\t\t\t</div>\n\t\t</div>\n\n";
        assert_eq!(body.matches(welcome).count(), 1);
        body = body.replace(welcome, &format!("{note}{welcome}"));
        let (before, after) = body
            .split_once("\t\t\t<div class=\"column about__image is-vertically-aligned-top is-left-padding-zero\">")
            .unwrap();
        let (_, after) = after.split_once("</div>\n").unwrap();
        body = format!("{before}{after}");
        body = body.replacen("The admin feels faster in WordPress 7.2. ", "", 1);
    }
    format!("{head}{start}{body}{end}{tail}")
}

/// Every About tab as each role that may see it.
#[test]
fn the_about_screens_are_php_s() {
    let mut failures = Vec::new();
    let mut seen = 0;
    for (role, file, status, php) in rows() {
        let screen = file.split('?').next().unwrap().trim_end_matches(".php");
        let Some(tab) = tab_of(screen).filter(|_| status == 200) else {
            continue;
        };
        seen += 1;
        let path = format!("/hs-admin/{screen}");
        let canonical = format!("{SITE}{path}");
        let ours = about(&Role(role), tab, &request(&canonical, &path, &BROWSER)).unwrap();
        let php = about_copy(&hs_admin_page(&php), tab);
        if ours != php {
            failures.push(format!("{role} {file}{}", first_difference(&php, &ours)));
        }
    }
    assert_eq!(seen, 13);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What the tabs no longer say: no release badge, no speed claim, and
/// WordPress's release copy under WordPress's name.
#[test]
fn the_about_screens_keep_wordpress_s_copy_as_its_own() {
    let path = "/hs-admin/about";
    let canonical = format!("{SITE}{path}");
    let page = |tab| {
        about(
            &Role("administrator"),
            tab,
            &request(&canonical, path, &BROWSER),
        )
        .unwrap()
    };
    let main = page(Tab::About);
    assert!(main.contains("<h1>WordPress 7.2</h1>"));
    assert!(main.contains("HyScribe serves WordPress 7.2."));
    assert!(!main.contains("about-release-badge"));
    assert!(!main.contains("faster"));
    for tab in [Tab::Credits, Tab::Freedoms, Tab::Privacy, Tab::Contribute] {
        let page = page(tab);
        let (_, content) = page
            .split_once("<div class=\"wrap about__container\">")
            .unwrap();
        let (content, _) = content.split_once("<!-- wpbody-content -->").unwrap();
        assert!(content.contains("WordPress"), "{tab:?}");
        assert!(!content.contains("HyScribe"), "{tab:?}");
    }
}
