// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const CHROME_137: &[u8] = b"Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36";
const CHROME_136: &[u8] = b"Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36";
const FIREFOX: &[u8] = b"Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";

fn request(query: &str) -> Request<'_> {
    Request {
        client_side_media: true,
        user_agent: CHROME_137,
        can_upload: true,
        query,
    }
}

#[test]
fn only_chromium_137_and_later_is_isolated() {
    assert!(supported(CHROME_137));
    assert!(supported(b"Chrome/200"));
    assert!(!supported(CHROME_136));
    assert!(!supported(FIREFOX));
    assert!(!supported(b""));
    for agent in [CHROME_136, FIREFOX, b""] {
        let request = Request {
            user_agent: agent,
            ..request("")
        };
        assert!(!sends_header(Screen::MediaNew, &request));
    }
    assert!(sends_header(Screen::MediaNew, &request("")));
}

#[test]
fn a_secure_site_or_localhost_is_a_secure_context() {
    assert!(client_side_media(true, "http://127.0.0.1:8081"));
    assert!(client_side_media(false, "http://localhost:8081"));
    assert!(client_side_media(false, "http://app.localhost"));
    assert!(!client_side_media(false, "http://127.0.0.1:8081"));
    assert!(!client_side_media(false, "http://localhost.example.test"));
    let insecure = Request {
        client_side_media: false,
        ..request("")
    };
    assert!(!sends_header(Screen::MediaNew, &insecure));
    assert!(!sends_header(Screen::Library { grid: true }, &insecure));
}

#[test]
fn a_user_who_cannot_upload_is_not_isolated() {
    let denied = Request {
        can_upload: false,
        ..request("")
    };
    for screen in [
        Screen::MediaNew,
        Screen::Library { grid: true },
        Screen::Editor,
        Screen::SiteEditor { block_theme: true },
    ] {
        assert!(sends_header(screen, &request("")), "{screen:?}");
        assert!(!sends_header(screen, &denied), "{screen:?}");
    }
}

#[test]
fn the_library_is_isolated_in_grid_mode_only() {
    assert!(sends_header(Screen::Library { grid: true }, &request("")));
    assert!(!sends_header(Screen::Library { grid: false }, &request("")));
    assert!(!sends_header(
        Screen::Library { grid: false },
        &request("mode=list")
    ));
}

#[test]
fn a_media_screen_ignores_the_action() {
    for query in ["action=other", "action[]=x", "action=edit", "action="] {
        assert!(sends_header(Screen::MediaNew, &request(query)), "{query}");
        assert!(
            sends_header(Screen::Library { grid: true }, &request(query)),
            "{query}"
        );
    }
}

#[test]
fn the_site_editor_is_not_isolated_for_a_page_builder() {
    let block = Screen::SiteEditor { block_theme: true };
    assert!(sends_header(block, &request("")));
    assert!(sends_header(block, &request("action=edit")));
    assert!(!sends_header(block, &request("action=elementor")));
    assert!(!sends_header(block, &request("action=")));
    assert!(!sends_header(block, &request("action[]=edit")));
}

#[test]
fn the_post_editor_is_not_isolated_for_a_page_builder() {
    assert!(sends_header(Screen::Editor, &request("post=1")));
    assert!(sends_header(Screen::Editor, &request("post=1&action=edit")));
    assert!(!sends_header(
        Screen::Editor,
        &request("post=1&action=other")
    ));
    assert!(!sends_header(Screen::Editor, &request("action=")));
}

#[test]
fn a_classic_themes_home_route_is_not_isolated() {
    let classic = Screen::SiteEditor { block_theme: false };
    assert!(!sends_header(classic, &request("")));
    assert!(!sends_header(classic, &request("p=%2F")));
    assert!(sends_header(classic, &request("p=%2Fpage")));
    assert!(sends_header(classic, &request("p=")));
    assert!(sends_header(
        Screen::SiteEditor { block_theme: true },
        &request("p=%2F")
    ));
}
