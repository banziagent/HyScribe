// SPDX-License-Identifier: AGPL-3.0-or-later

//! The position block support: `wp_render_position_support()`, its sticky
//! and fixed rules for the default state and each viewport state.

use hyscribe_html::TagProcessor;
use hyscribe_phpser::Value;
use hyscribe_theme_json::GlobalStyles;

use crate::layout::{Rule, has_support, rule, string};
use crate::registry::BlockType;

/// `wp_get_position_support_styles()`: the rules of a position
/// configuration, none when it is not an allowed type.
fn styles(selector: &str, position: &Value, allowed: &[&str]) -> Vec<Rule> {
    let kind = match position.get_str("type") {
        Some(Value::String(kind)) => String::from_utf8_lossy(kind).into_owned(),
        _ => return Vec::new(),
    };
    if !allowed.contains(&kind.as_str()) {
        return Vec::new();
    }
    let mut rules = Vec::new();
    for side in ["top", "right", "bottom", "left"] {
        let Some(value) = position.get_str(side).filter(|v| **v != Value::Null) else {
            continue;
        };
        let mut value = value.clone();
        if side == "top" {
            // Zero needs a unit inside `calc()`, and the admin bar's height
            // is added.
            if value == string("0") || value == Value::Int(0) {
                value = string("0px");
            }
            let text = String::from_utf8_lossy(&value.to_php_string()).into_owned();
            value = string(format!(
                "calc({text} + var(--wp-admin--admin-bar--position-offset, 0px))"
            ));
        }
        rules.push(rule(selector.to_owned(), &[(side, value)]));
    }
    rules.push(rule(
        selector.to_owned(),
        &[("position", string(kind)), ("z-index", string("10"))],
    ));
    rules
}

/// Whether the style has a position, in the default state or a viewport
/// state.
fn has_position(style: &Value) -> bool {
    let set = |node: &Value| node.get_str("position").is_some_and(|p| !p.is_empty());
    set(style)
        || style
            .as_array()
            .unwrap_or_default()
            .iter()
            .any(|(key, node)| {
                matches!(key, hyscribe_phpser::Key::String(k) if k.starts_with(b"@"))
                    && matches!(node, Value::Array(_))
                    && set(node)
            })
}

/// `wp_render_position_support( $block_content, $block )`: the block's
/// content with the container class, and the rules for the block supports
/// store. `class` makes the unique container class name.
pub(crate) fn render(
    html: Vec<u8>,
    attributes: &Value,
    block_type: &BlockType,
    global: &GlobalStyles,
    class: &mut dyn FnMut() -> String,
) -> (Vec<u8>, Vec<Rule>) {
    let style = match attributes.get_str("style") {
        Some(style @ Value::Array(_)) if has_support(block_type, &["position"]) => style,
        _ => return (html, Vec::new()),
    };
    if !has_position(style) {
        return (html, Vec::new());
    }
    let on = |name| global.setting(&["position", name]) == Some(&Value::Bool(true));
    let mut allowed = Vec::new();
    if on("sticky") {
        allowed.push("sticky");
    }
    if on("fixed") {
        allowed.push("fixed");
    }
    let class = class();
    let selector = format!(".{class}");
    let base = style.get_str("position").filter(|p| **p != Value::Null);
    let base_styles = base.map_or_else(Vec::new, |base| styles(&selector, base, &allowed));
    let mut rules = Vec::new();
    let mut classes: Vec<String> = Vec::new();
    let type_of = |position: &Value| {
        String::from_utf8_lossy(
            &position
                .get_str("type")
                .map(Value::to_php_string)
                .unwrap_or_default(),
        )
        .into_owned()
    };
    if !base_styles.is_empty() {
        classes.push(format!(
            "is-position-{}",
            base.map(type_of).unwrap_or_default()
        ));
        rules = base_styles;
    }
    let has_base = !rules.is_empty();
    for (breakpoint, media_query) in global.viewport_media_queries() {
        let Some(own) = style
            .get_path(&[&breakpoint, "position"])
            .filter(|p| matches!(p, Value::Array(entries) if !entries.is_empty()))
        else {
            continue;
        };
        // A state inherits what it does not set from the default.
        let position = match base {
            Some(Value::Array(_)) => replace(base.unwrap_or(own), own),
            _ => own.clone(),
        };
        let mut viewport = styles(&selector, &position, &allowed);
        if !viewport.is_empty() {
            classes.push(format!("is-position-{}", type_of(&position)));
        } else if has_base {
            viewport = vec![rule(selector.clone(), &[("position", string("static"))])];
        } else {
            continue;
        }
        for rule in &mut viewport {
            rule.group = Some(media_query.clone());
        }
        rules.extend(viewport);
    }
    if rules.is_empty() {
        return (html, rules);
    }
    let mut tags = TagProcessor::new(&html);
    if tags.next_tag(None, None) {
        tags.add_class(class.as_bytes());
        let mut seen: Vec<&String> = Vec::new();
        for class in &classes {
            if !seen.contains(&class) {
                seen.push(class);
                tags.add_class(class.as_bytes());
            }
        }
    }
    (tags.get_updated_html().to_vec(), rules)
}

/// `array_replace( $base, $own )`.
fn replace(base: &Value, own: &Value) -> Value {
    let mut merged = base.as_array().unwrap_or_default().to_vec();
    for (key, value) in own.as_array().unwrap_or_default() {
        match merged.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value.clone(),
            None => merged.push((key.clone(), value.clone())),
        }
    }
    Value::Array(merged)
}

#[cfg(test)]
mod tests;
