// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_testkit::hs_admin_page;

use super::*;
use crate::about::tests::rows;
use crate::tests::{BROWSER, Role, SITE, first_difference, request};

/// The preloads a recorded page carries, as the memo `preloaded()` gives.
fn recorded_preloads(page: &str) -> Value {
    let from = page.find("createPreloadingMiddleware( ").unwrap() + 28;
    let to = from + page[from..].find(" ) );\n").unwrap();
    json_decode(page[from..to].as_bytes()).unwrap()
}

/// The Font Library and Connectors as the administrator sees them.
#[test]
fn the_boot_screens_are_php_s() {
    let mut seen = 0;
    for (role, file, status, php) in rows() {
        let screen = file.trim_end_matches(".php");
        let Some(boot) = Boot::of(screen).filter(|_| status == 200) else {
            continue;
        };
        seen += 1;
        let path = format!("/hs-admin/{screen}");
        let canonical = format!("{SITE}{path}");
        let preloads = recorded_preloads(&php);
        let ours = boot_page(
            &Role(role),
            boot,
            &preloads,
            &request(&canonical, &path, &BROWSER),
        )
        .unwrap();
        let php = hs_admin_page(&php);
        assert!(ours == php, "{file}{}", first_difference(&php, &ours));
    }
    assert_eq!(seen, 2);
}

/// Other users are turned away by the menu.
#[test]
fn the_boot_screens_turn_users_away() {
    for (role, file, status, _) in rows() {
        let screen = file.trim_end_matches(".php");
        let Some(boot) = Boot::of(screen).filter(|_| status == 403) else {
            continue;
        };
        let path = format!("/hs-admin/{screen}");
        let canonical = format!("{SITE}{path}");
        let page = boot_page(
            &Role(role),
            boot,
            &Value::Null,
            &request(&canonical, &path, &BROWSER),
        );
        assert!(page.is_none(), "{role} {file}");
    }
}

#[test]
fn the_boot_screens_are_named_and_preload_two_paths() {
    assert_eq!(Boot::of("font-library"), Some(Boot::FontLibrary));
    assert_eq!(Boot::of("options-connectors"), Some(Boot::Connectors));
    assert_eq!(Boot::of("tools"), None);
    let paths = preload_paths();
    assert_eq!(paths.len(), 2);
    assert_eq!(paths[1], ("OPTIONS", "/wp/v2/settings".to_string()));
}
