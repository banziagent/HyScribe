// SPDX-License-Identifier: AGPL-3.0-or-later

//! `block_core_navigation_add_support_classes_to_container()`: the
//! navigation block's `render_block` filter that gives its inner lists the
//! state class of the outer block, a class scoping each viewport layout's
//! custom properties, and takes off them the custom CSS class the lists'
//! wrapper attributes carried.

use hyscribe_html::{Attribute, TagProcessor};
use hyscribe_phpser::{Key, Value, is_empty_string};

use crate::blocks::Block;
use crate::layout::{Rule, string};
use crate::template::Renderer;

const CUSTOM_CSS: &[u8] = b"wp-custom-css-";

impl Renderer<'_> {
    /// The filter's work on one rendered navigation block, and the rules
    /// for the block supports store.
    pub(crate) fn navigation_containers(&mut self, block: &Block, html: Vec<u8>) -> Vec<u8> {
        if block.name.as_deref() != Some("core/navigation") || is_empty_string(&html) {
            return html;
        }
        let attributes = Value::Array(block.attrs.clone().unwrap_or_default());
        let style = array_of(attributes.get_str("style"));
        let base_layout = array_of(attributes.get_str("layout"));
        let queries = self.context.theme.global.viewport_media_queries();
        let mut declared = Vec::new();
        for (breakpoint, media_query) in queries {
            let viewport = array_of(style.get_str(&breakpoint));
            let viewport_layout = array_of(viewport.get_str("layout"));
            if matches!(&viewport_layout, Value::Array(entries) if entries.is_empty()) {
                continue;
            }
            let layout = array_replace(&base_layout, &viewport_layout);
            declared.push((layout_declarations(&layout), media_query));
        }
        let mut tags = TagProcessor::new(&html);
        if !tags.next_tag(None, None) {
            return html;
        }
        let state_class = match tags.get_attribute(b"class") {
            Some(Attribute::Value(classes)) => find_state_class(&classes),
            _ => None,
        };
        let custom_css_class = tags
            .class_list()
            .into_iter()
            .find(|class| class.starts_with(CUSTOM_CSS));
        let mut layout_class = None;
        if !declared.is_empty() {
            let class = self.unique_id("wp-block-navigation-");
            // Both navigation classes, so the rule overrides the default
            // custom properties of `.wp-block-navigation.items-*`.
            let selector = format!(
                ".wp-block-navigation.{0},.wp-block-navigation.wp-block-navigation__container.{0}",
                String::from_utf8_lossy(&class)
            );
            for (declarations, media_query) in declared {
                self.assets.rules.push(Rule {
                    selector: selector.clone(),
                    declarations,
                    group: Some(media_query),
                });
            }
            tags.add_class(&class);
            layout_class = Some(class);
        }
        if state_class.is_none() && layout_class.is_none() && custom_css_class.is_none() {
            return html;
        }
        while tags.next_tag(None, None) {
            // A nested navigation block, in a custom overlay, keeps its own.
            let nested = tags.has_class(b"wp-block-navigation") == Some(true)
                && tags.has_class(b"wp-block-navigation__container") != Some(true);
            if nested {
                break;
            }
            if tags.has_class(b"wp-block-navigation__container") != Some(true) {
                continue;
            }
            if let Some(class) = &custom_css_class {
                tags.remove_class(class);
            }
            if let Some(class) = &layout_class {
                tags.add_class(class);
            }
            let Some(class) = &state_class else { continue };
            let held = matches!(
                tags.get_attribute(b"class"),
                Some(Attribute::Value(classes)) if find_state_class(&classes).is_some()
            );
            if !held {
                tags.add_class(class);
            }
        }
        tags.get_updated_html().to_vec()
    }
}

/// An attribute that is an array, else an empty one.
fn array_of(value: Option<&Value>) -> Value {
    match value {
        Some(array @ Value::Array(_)) => array.clone(),
        _ => Value::Array(Vec::new()),
    }
}

/// `array_replace( $base, $replacements )`.
fn array_replace(base: &Value, replacements: &Value) -> Value {
    let mut merged: Vec<(Key, Value)> = base.as_array().unwrap_or_default().to_vec();
    for (key, value) in replacements.as_array().unwrap_or_default() {
        match merged.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value.clone(),
            None => merged.push((key.clone(), value.clone())),
        }
    }
    Value::Array(merged)
}

/// The first `wp-states-` class of eight lower case hex digits, as the
/// pattern `\bwp-states-[a-f0-9]{8}\b` finds it.
fn find_state_class(classes: &[u8]) -> Option<Vec<u8>> {
    const PREFIX: &[u8] = b"wp-states-";
    let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let len = PREFIX.len() + 8;
    (0..classes.len().saturating_sub(len - 1)).find_map(|start| {
        let found = classes.get(start..start + len)?;
        let digits = found.strip_prefix(PREFIX)?;
        let boundary_before = start
            .checked_sub(1)
            .and_then(|before| classes.get(before))
            .is_none_or(|&b| !word(b));
        let boundary_after = classes.get(start + len).is_none_or(|&b| !word(b));
        let hex = digits
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (hex && boundary_before && boundary_after).then(|| found.to_vec())
    })
}

/// `block_core_navigation_get_layout_custom_property_declarations()`.
fn layout_declarations(layout: &Value) -> Vec<(String, Value)> {
    let justify = match layout.get_str("justifyContent") {
        Some(Value::String(value)) => value.clone(),
        _ => b"left".to_vec(),
    };
    let (justification, justify) = match justify.as_slice() {
        b"left" => ("flex-start", b"left".to_vec()),
        b"center" => ("center", justify),
        b"right" => ("flex-end", justify),
        b"space-between" => ("space-between", justify),
        _ => ("flex-start", b"left".to_vec()),
    };
    let vertical = layout.get_str("orientation") == Some(&string("vertical"));
    let (align, justified) = if vertical {
        let align = if matches!(justify.as_slice(), b"center" | b"right") {
            justification
        } else {
            "flex-start"
        };
        let justified = if justify == b"left" {
            "initial"
        } else {
            justification
        };
        (align, justified)
    } else {
        ("center", justification)
    };
    let wrap = if layout.get_str("flexWrap") == Some(&string("nowrap")) {
        "nowrap"
    } else {
        "wrap"
    };
    [
        ("--navigation-layout-justification-setting", justification),
        (
            "--navigation-layout-direction",
            if vertical { "column" } else { "row" },
        ),
        ("--navigation-layout-wrap", wrap),
        ("--navigation-layout-justify", justified),
        ("--navigation-layout-align", align),
    ]
    .map(|(property, value)| (property.to_owned(), string(value)))
    .to_vec()
}

#[cfg(test)]
mod tests;
