// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn icon_names_have_a_collection_and_a_name() {
    for name in ["core-admin/home", "a/b", "0a/b_c-d", "x1/9"] {
        assert!(is_valid_icon_name(name), "{name}");
    }
    for name in [
        "",
        "home",
        "/home",
        "core/",
        "core-admin/-home",
        "core-admin/home-",
        "-core/home",
        "Core/home",
        "core/home/more",
        "core/ho me",
        "core/_a",
        "core/a_",
        "core//a",
    ] {
        assert!(!is_valid_icon_name(name), "{name:?}");
    }
}

#[test]
fn dashicons_map_to_registered_icons_only() {
    assert_eq!(
        admin_icon_name_for_dashicon("dashicons-dashboard"),
        Some("core-admin/dashboard")
    );
    assert_eq!(admin_icon_name_for_dashicon("dashicons-nothing"), None);
    assert_eq!(admin_icon_name_for_dashicon("core-admin/home"), None);
    assert!(is_registered("core-admin/home"));
    assert!(!is_registered("core-admin/nothing"));
    assert!(!is_registered("core/home"));
}

#[test]
fn every_dashicon_replacement_is_a_registered_icon() {
    let registry = registry();
    assert!(registry.dashicons.len() > 100);
    for (dashicon, icon) in &registry.dashicons {
        assert_eq!(
            admin_icon_name_for_dashicon(dashicon),
            Some(icon.as_str()),
            "{dashicon}"
        );
    }
}

#[test]
fn an_icon_is_sized_and_hidden_from_assistive_technology() {
    let svg = wp_get_icon("core-admin/home", 16, "", "");
    assert!(svg.starts_with(
        "<svg aria-hidden=\"true\" focusable=\"false\" height=\"16\" width=\"16\" xmlns="
    ));
    assert!(svg.trim_end().ends_with("</svg>"));
}

#[test]
fn a_labelled_icon_is_an_image_with_classes() {
    let svg = wp_get_icon("core-admin/home", 24, " a  b\n", "Home");
    assert!(svg.contains("role=\"img\""));
    assert!(svg.contains("aria-label=\"Home\""));
    assert!(svg.contains("class=\"a b\""));
    assert!(!svg.contains("aria-hidden"));
    assert!(!svg.contains("focusable"));
}

#[test]
fn an_unregistered_icon_is_empty() {
    assert_eq!(wp_get_icon("core-admin/nothing", 24, "", ""), "");
}
