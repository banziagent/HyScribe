// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_phpser::json_decode;

use super::*;
use crate::blocks::parse_blocks;
use crate::fixture::DefaultInstall;
use crate::layout::stylesheet;
use crate::site::Request;
use crate::theme::twentytwentyfive;

fn layout(json: &str) -> Value {
    json_decode(json.as_bytes()).unwrap()
}

fn declared(json: &str) -> Vec<(String, String)> {
    layout_declarations(&layout(json))
        .into_iter()
        .map(|(property, value)| (property, String::from_utf8(value.to_php_string()).unwrap()))
        .collect()
}

fn values(json: &str) -> Vec<String> {
    declared(json).into_iter().map(|(_, value)| value).collect()
}

/// The custom properties of a layout, by justification, orientation and
/// wrap: the order is justification, direction, wrap, justify, align.
#[test]
fn layouts_give_their_custom_properties() {
    assert_eq!(
        declared("{}")[0].0,
        "--navigation-layout-justification-setting"
    );
    assert_eq!(
        values("{}"),
        ["flex-start", "row", "wrap", "flex-start", "center"]
    );
    assert_eq!(
        values(r#"{"justifyContent":"space-between","flexWrap":"nowrap"}"#),
        ["space-between", "row", "nowrap", "space-between", "center"]
    );
    assert_eq!(
        values(r#"{"justifyContent":"right","orientation":"vertical"}"#),
        ["flex-end", "column", "wrap", "flex-end", "flex-end"]
    );
    assert_eq!(
        values(r#"{"justifyContent":"center","orientation":"vertical"}"#),
        ["center", "column", "wrap", "center", "center"]
    );
    assert_eq!(
        values(r#"{"orientation":"vertical"}"#),
        ["flex-start", "column", "wrap", "initial", "flex-start"]
    );
    assert_eq!(
        values(r#"{"justifyContent":"space-between","orientation":"vertical"}"#),
        [
            "space-between",
            "column",
            "wrap",
            "space-between",
            "flex-start"
        ]
    );
    // A justification that is not one, or not a string, is the left.
    assert_eq!(values(r#"{"justifyContent":"stretch"}"#), values("{}"));
    assert_eq!(values(r#"{"justifyContent":["left"]}"#), values("{}"));
    // Only the exact words count.
    assert_eq!(
        values(r#"{"orientation":"Vertical","flexWrap":"NoWrap"}"#),
        values("{}")
    );
}

/// `array_replace()` keeps the order of the first array and appends new keys.
#[test]
fn a_viewport_layout_replaces_the_base_layout() {
    let merged = array_replace(&layout(r#"{"a":1,"b":2}"#), &layout(r#"{"b":3,"c":4}"#));
    assert_eq!(merged, layout(r#"{"a":1,"b":3,"c":4}"#));
    assert_eq!(
        array_replace(&Value::Null, &Value::Null),
        Value::Array(Vec::new())
    );
}

#[test]
fn only_arrays_are_taken_as_attributes() {
    assert_eq!(array_of(None), Value::Array(Vec::new()));
    assert_eq!(array_of(Some(&Value::Null)), Value::Array(Vec::new()));
    let array = layout(r#"{"a":1}"#);
    assert_eq!(array_of(Some(&array)), array);
}

/// `\bwp-states-[a-f0-9]{8}\b` in a class attribute.
#[test]
fn the_state_class_is_found_as_the_pattern_finds_it() {
    let found =
        |classes: &str| find_state_class(classes.as_bytes()).map(|c| String::from_utf8(c).unwrap());
    assert_eq!(
        found("wp-states-0123abcd"),
        Some("wp-states-0123abcd".into())
    );
    assert_eq!(
        found("a wp-block-navigation wp-states-0123abcd b"),
        Some("wp-states-0123abcd".into())
    );
    assert_eq!(
        found("x wp-states-0123abcd"),
        Some("wp-states-0123abcd".into())
    );
    assert_eq!(found("wp-states-0123abc"), None);
    assert_eq!(found("wp-states-0123abcde"), None);
    assert_eq!(found("wp-states-0123ABCD"), None);
    assert_eq!(found("wp-states-0123abcg"), None);
    assert_eq!(found("xwp-states-0123abcd"), None);
    assert_eq!(found("_wp-states-0123abcd"), None);
    // A hyphen is a boundary.
    assert_eq!(
        found("a-wp-states-0123abcd-b"),
        Some("wp-states-0123abcd".into())
    );
    // A later one is found when an earlier does not match.
    assert_eq!(
        found("wp-states-0123abcde wp-states-89abcdef"),
        Some("wp-states-89abcdef".into())
    );
    assert_eq!(found(""), None);
}

const LISTS: &str = "<nav class=\"wp-block-navigation\"><ul class=\"wp-block-navigation__container wp-block-navigation\"><li>x</li></ul></nav>";

/// What the filter makes of `html` for a navigation block with `attrs`, with
/// the last `wp_unique_id()` at 141, and the stylesheet it adds.
fn filtered(name: &str, attrs: &str, html: &str) -> (String, String) {
    let theme = twentytwentyfive();
    let request = Request::default();
    let site = DefaultInstall {
        home: b"http://127.0.0.1:8081".to_vec(),
    };
    let mut renderer = Renderer::new(&theme, &site, &request);
    renderer.unique_id = 141;
    let markup = format!("<!-- wp:{name} {attrs} /-->");
    let block = &parse_blocks(markup.as_bytes())[0];
    let out = renderer.navigation_containers(block, html.as_bytes().to_vec());
    (
        String::from_utf8(out).unwrap(),
        stylesheet(&renderer.assets.rules),
    )
}

/// A viewport layout gives the block and its lists a class, and a rule of
/// custom properties for the viewport; as PHP gives them for the markup.
#[test]
fn a_viewport_layout_scopes_its_custom_properties() {
    let (html, css) = filtered(
        "navigation",
        r#"{"overlayMenu":"never","style":{"@mobile":{"layout":{"orientation":"vertical","justifyContent":"center"}}}}"#,
        LISTS,
    );
    assert_eq!(
        html,
        "<nav class=\"wp-block-navigation wp-block-navigation-142\"><ul class=\"wp-block-navigation__container wp-block-navigation wp-block-navigation-142\"><li>x</li></ul></nav>"
    );
    assert_eq!(
        css,
        "@media (width <= 480px){.wp-block-navigation.wp-block-navigation-142,.wp-block-navigation.wp-block-navigation__container.wp-block-navigation-142{--navigation-layout-justification-setting:center;--navigation-layout-direction:column;--navigation-layout-wrap:wrap;--navigation-layout-justify:center;--navigation-layout-align:center;}}"
    );
    // The base layout carries over to a viewport that changes some of it.
    let (_, css) = filtered(
        "navigation",
        r#"{"layout":{"type":"flex","justifyContent":"right"},"style":{"@mobile":{"layout":{"flexWrap":"nowrap"}},"@tablet":{"layout":{"orientation":"vertical","justifyContent":"left"}}}}"#,
        LISTS,
    );
    assert_eq!(
        css,
        "@media (width <= 480px){.wp-block-navigation.wp-block-navigation-142,.wp-block-navigation.wp-block-navigation__container.wp-block-navigation-142{--navigation-layout-justification-setting:flex-end;--navigation-layout-direction:row;--navigation-layout-wrap:nowrap;--navigation-layout-justify:flex-end;--navigation-layout-align:center;}}@media (480px < width <= 782px){.wp-block-navigation.wp-block-navigation-142,.wp-block-navigation.wp-block-navigation__container.wp-block-navigation-142{--navigation-layout-justification-setting:flex-start;--navigation-layout-direction:column;--navigation-layout-wrap:wrap;--navigation-layout-justify:initial;--navigation-layout-align:flex-start;}}"
    );
}

/// A viewport with no layout, or a layout that is no array, adds nothing.
#[test]
fn a_viewport_without_a_layout_adds_nothing() {
    for attrs in [
        r#"{"style":{"@mobile":{"layout":[]}}}"#,
        r#"{"style":{"@mobile":{"layout":"x"}}}"#,
        r#"{"style":{"@mobile":"x"}}"#,
        r#"{"style":"x"}"#,
        "{}",
    ] {
        assert_eq!(
            filtered("navigation", attrs, LISTS),
            (LISTS.to_owned(), String::new()),
            "{attrs}"
        );
    }
}

/// The state class of the block goes to its lists, once; the custom CSS
/// class comes off them; a nested navigation block is left alone.
#[test]
fn the_lists_take_the_state_class_and_lose_the_custom_css_class() {
    let (html, _) = filtered(
        "navigation",
        "{}",
        "<nav class=\"wp-block-navigation wp-states-0123abcd wp-custom-css-1a2b3c4d\"><ul class=\"wp-block-navigation__container wp-block-navigation wp-custom-css-1a2b3c4d\"></ul><ul class=\"other\"></ul><ul class=\"wp-block-navigation__container\"></ul><nav class=\"wp-block-navigation\"><ul class=\"wp-block-navigation__container\"></ul></nav></nav>",
    );
    assert_eq!(
        html,
        "<nav class=\"wp-block-navigation wp-states-0123abcd wp-custom-css-1a2b3c4d\"><ul class=\"wp-block-navigation__container wp-block-navigation wp-states-0123abcd\"></ul><ul class=\"other\"></ul><ul class=\"wp-block-navigation__container wp-states-0123abcd\"></ul><nav class=\"wp-block-navigation\"><ul class=\"wp-block-navigation__container\"></ul></nav></nav>"
    );
}

/// Other blocks, empty output and output with no tag are left as they are.
#[test]
fn other_output_is_left_alone() {
    let kept = |name: &str, html: &str| {
        assert_eq!(
            filtered(name, "{}", html),
            (html.to_owned(), String::new()),
            "{name} {html}"
        );
    };
    kept("group", LISTS);
    kept(
        "group",
        "<div class=\"wp-states-0123abcd\"><ul class=\"wp-block-navigation__container\"></ul></div>",
    );
    kept("navigation", "");
    kept("navigation", "0");
    kept("navigation", "no tag here");
    // Nothing to give the lists.
    kept("navigation", LISTS);
    kept("navigation", "<nav class=\"x wp-states-0123abc\"></nav>");
    // A class attribute with no value has no state class either.
    kept("navigation", "<nav class></nav>");
}

/// A list that has the state class already keeps just that one.
#[test]
fn a_list_with_the_state_class_is_not_given_another() {
    let held = "<nav class=\"wp-block-navigation wp-states-0123abcd\"><ul class=\"wp-block-navigation__container wp-states-0123abcd\"></ul></nav>";
    assert_eq!(
        filtered("navigation", "{}", held),
        (held.to_owned(), String::new())
    );
}
