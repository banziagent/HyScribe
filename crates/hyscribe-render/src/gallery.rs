// SPDX-License-Identifier: AGPL-3.0-or-later

//! The gallery block, `block_core_gallery_render()` for saved images: a
//! unique class whose column gap goes to the block supports stylesheet,
//! and the `data-id` its images get from `render_block_data`, the context
//! its images' lightboxes read and the lightbox navigation labels, and the
//! `disable-layout-styles` theme support, and the breakpoints the theme's
//! `viewport` setting names. The images of `dynamicContent` and the
//! `randomOrder` shuffle are in `dynamic`.

mod dynamic;

use hyscribe_html::TagProcessor;
use hyscribe_kses::esc_attr;
use hyscribe_phpser::{Key, Value, isset, lookup, php_trim};
use hyscribe_theme_json::kebab_case;

use crate::blocks::{Block, is_pcre_space};
use crate::core_blocks::prepared;
use crate::formatting::contains;
use crate::layout::Rule;
use crate::lightbox::GalleryContext;
use crate::template::Renderer;

const FALLBACK_GAP: &str = "var( --wp--style--gallery-gap-default, var( --gallery-block--gutter-size, var( --wp--style--block-gap, 0.5em ) ) )";

impl Renderer<'_> {
    /// `block_core_gallery_render()` over the saved markup.
    pub(crate) fn gallery(&mut self, block: &Block) -> Vec<u8> {
        let mut block = block.clone();
        block.inner_blocks.iter_mut().for_each(data_id);
        let parsed = block.attrs.as_deref().unwrap_or_default();
        let attributes = prepared("core/gallery", parsed);
        // `block_core_gallery_render_context()`, and what the gallery
        // provides: its images' lightboxes read both.
        let id = crate::lightbox::uniqid();
        let context = GalleryContext {
            id: id.clone(),
            button_type: attributes.get_str("navigationButtonType").cloned(),
        };
        let outer = self.gallery.replace(context);
        let saved = self.saved_markup(&block);
        // In dynamic mode the images are found at render time and the saved
        // markup is at most the caption.
        let dynamic = attributes
            .get_str("dynamicContent")
            .filter(|source| !source.is_empty());
        let content = match dynamic {
            Some(source) => {
                self.dynamic_gallery(&block, &attributes, source, is_flex(&attributes), &saved)
            }
            None => Some(saved),
        };
        self.gallery = outer;
        // With no image there is nothing to show, not even a caption.
        let Some(content) = content else {
            return Vec::new();
        };
        let updated = self.gallery_styles(&attributes, content);
        // `randomOrder` shuffles the image figures, after the styles.
        let updated = if attributes
            .get_str("randomOrder")
            .is_some_and(|random| !random.is_empty())
        {
            dynamic::shuffle_images(&updated, dynamic::random_below)
        } else {
            updated
        };
        self.gallery_lightbox(updated, &id)
    }

    /// The gallery's unique class and the gap, columns and aspect ratio
    /// rules it scopes to it.
    fn gallery_styles(&mut self, attributes: &Value, content: Vec<u8>) -> Vec<u8> {
        let is_flex = is_flex(attributes);
        let mut tags = TagProcessor::new(&content);
        tags.next_tag(None, None);
        let style = attributes
            .get_str("style")
            .filter(|s| s.as_array().is_some());
        // The breakpoints the theme's `viewport` setting names.
        let queries = self.context.theme.global.viewport_media_queries();
        let viewport = |breakpoint: &str| style.and_then(|style| style.get_str(breakpoint));
        // The gap, columns and cropping are flex only and left out by a theme
        // that supports `disable-layout-styles`, but the aspect ratio
        // applies in every layout.
        let gap = is_flex && !self.context.site.theme_supports("disable-layout-styles");
        let has_ratio = queries
            .iter()
            .any(|(breakpoint, _)| ratio_of(viewport(breakpoint)).is_some());
        if !gap && !has_ratio {
            return tags.get_updated_html().to_vec();
        }
        let class = String::from_utf8_lossy(&self.unique_id("wp-block-gallery-")).into_owned();
        tags.add_class(class.as_bytes());
        let selector = format!(".wp-block-gallery.{class}");
        let global = self
            .context
            .theme
            .global
            .styles()
            .get_path(&["blocks", "core/gallery"]);
        let own = block_gap(style);
        let gap_rule =
            |gap: &Value, group: Option<&str>| rule(&selector, group, &[(GAP, column_gap(gap))]);
        let mut rules = Vec::new();
        if gap {
            // The gallery's flex layout recalculates the images' widths from
            // the gap, so it can keep the selected number of columns.
            let gap = own
                .or_else(|| block_gap(global))
                .cloned()
                .unwrap_or(Value::Null);
            rules.push(gap_rule(&gap, None));
        }
        for (breakpoint, query) in &queries {
            let viewport = viewport(breakpoint);
            if gap {
                let global_viewport = block_gap(global.and_then(|g| g.get_str(breakpoint)));
                if let (Some(gap), _, _) | (None, None, Some(gap)) =
                    (block_gap(viewport), own, global_viewport)
                    && *gap != Value::Null
                {
                    rules.push(gap_rule(gap, Some(query.as_str())));
                }
                rules.extend(flex_rules(&format!(".{class}"), viewport, query));
            }
            rules.extend(ratio_rules(&format!(".{class}"), viewport, query));
        }
        self.assets.rules.extend(rules);
        tags.get_updated_html().to_vec()
    }
}

/// Whether the gallery has a flex layout: galleries from before layout
/// variations have no layout, and missing or malformed layout data keeps
/// them flex.
fn is_flex(attributes: &Value) -> bool {
    match attributes.get_path(&["layout", "type"]) {
        Some(Value::String(kind)) => kind.is_empty() || kind == b"flex",
        _ => true,
    }
}

/// The custom property the flex layout reads the gap from.
const GAP: &str = "--wp--style--unstable-gallery-gap";

fn rule(selector: &str, group: Option<&str>, declarations: &[(&str, Vec<u8>)]) -> Rule {
    Rule {
        selector: selector.to_string(),
        declarations: declarations
            .iter()
            .map(|(property, value)| (property.to_string(), Value::String(value.clone())))
            .collect(),
        group: group.map(str::to_string),
    }
}

/// The number `\d+(\.\d+)?` at the start of `text`: what follows it.
fn number(text: &[u8]) -> Option<&[u8]> {
    let digits = |text: &[u8]| text.iter().take_while(|b| b.is_ascii_digit()).count();
    let rest = text.get(digits(text)..).filter(|_| digits(text) > 0)?;
    match rest.strip_prefix(b".") {
        Some(fraction) if digits(fraction) > 0 => fraction.get(digits(fraction)..),
        _ => Some(rest),
    }
}

/// `\s*` at the start of `text`: what follows it.
fn spaces(text: &[u8]) -> &[u8] {
    let count = text.iter().take_while(|&&b| is_pcre_space(b)).count();
    text.get(count..).unwrap_or_default()
}

/// The viewport's `aspectRatio` when `block_core_gallery_is_valid_aspect_ratio()`
/// accepts it, `trim()`med: `auto`, or a number or two numbers around a `/`.
fn ratio_of(viewport: Option<&Value>) -> Option<Vec<u8>> {
    let Some(Value::String(ratio)) = viewport.and_then(|v| v.get_str("aspectRatio")) else {
        return None;
    };
    let ratio = php_trim(ratio);
    let valid = ratio == b"auto"
        || number(ratio).is_some_and(|rest| {
            rest.is_empty()
                || spaces(rest)
                    .strip_prefix(b"/")
                    .and_then(|rest| number(spaces(rest)))
                    .is_some_and(<[u8]>::is_empty)
        });
    valid.then(|| ratio.to_vec())
}

/// `block_core_gallery_get_responsive_aspect_ratio_style_rules()`.
fn ratio_rules(selector: &str, viewport: Option<&Value>, query: &str) -> Vec<Rule> {
    let Some(ratio) = ratio_of(viewport) else {
        return Vec::new();
    };
    let important = |value: &[u8]| [value, b" !important"].concat();
    // `revert-layer` drops the base ratio, so a lazy image keeps the ratio of
    // its `width` and `height` until it loads.
    let declarations = if ratio == b"auto" {
        vec![("aspect-ratio", b"revert-layer !important".to_vec())]
    } else {
        vec![
            ("aspect-ratio", important(&ratio)),
            ("object-fit", b"cover !important".to_vec()),
        ]
    };
    let selector = format!(
        "{selector}.wp-block-gallery.has-nested-images figure.wp-block-image:not(#individual-image) img"
    );
    vec![rule(&selector, Some(query), &declarations)]
}

/// `block_core_gallery_get_responsive_flex_style_rules()`.
fn flex_rules(selector: &str, viewport: Option<&Value>, query: &str) -> Vec<Rule> {
    let Some(viewport) = viewport.filter(|v| v.as_array().is_some()) else {
        return Vec::new();
    };
    let image = format!(
        "{selector}.wp-block-gallery.has-nested-images:where(.is-layout-flex) figure.wp-block-image:not(#individual-image)"
    );
    let important = |value: &str| format!("{value} !important").into_bytes();
    let mut rules = Vec::new();
    if let Some(Value::Int(columns @ 1..=8)) = viewport.get_str("columns") {
        let width = if *columns == 1 {
            "100%".to_string()
        } else {
            format!(
                "calc((100% - (var(--wp--style--unstable-gallery-gap, 16px) * {})) / {columns})",
                columns - 1
            )
        };
        rules.push(rule(&image, Some(query), &[("width", important(&width))]));
    }
    let Some(Value::Bool(crop)) = viewport.get_str("imageCrop") else {
        return rules;
    };
    let cropped = *crop;
    let display =
        |cropped_value: &str, loose: &str| important(if cropped { cropped_value } else { loose });
    let align = if cropped {
        vec![
            ("align-self", important("inherit")),
            ("margin-bottom", important("0")),
        ]
    } else {
        vec![
            ("align-self", important("auto")),
            ("margin-top", important("0")),
            ("margin-bottom", important("auto")),
        ]
    };
    rules.push(rule(&image, Some(query), &align));
    rules.push(rule(
        &format!("{image} > div:not(.components-drop-zone)"),
        Some(query),
        &[("display", display("flex", "block"))],
    ));
    rules.push(rule(
        &format!("{image} > a"),
        Some(query),
        &[("display", display("flex", "inline-block"))],
    ));
    let fill: Vec<(&str, Vec<u8>)> = if cropped {
        vec![
            ("width", important("100%")),
            ("flex", important("1 0 0%")),
            ("height", important("100%")),
            ("object-fit", important("cover")),
        ]
    } else {
        vec![
            ("width", important("auto")),
            ("flex", important("0 1 auto")),
            ("height", important("auto")),
            ("object-fit", important("fill")),
        ]
    };
    rules.push(rule(&format!("{image} a,{image} img"), Some(query), &fill));
    rules
}

/// `$style['spacing']['blockGap']` when `spacing` is an array holding the
/// key, a null value included (`array_key_exists()`).
fn block_gap(style: Option<&Value>) -> Option<&Value> {
    style
        .and_then(|style| style.get_str("spacing"))
        .and_then(Value::as_array)
        .and_then(|spacing| lookup(spacing, "blockGap"))
}

/// `block_core_gallery_data_id_backcompatibility()` for one inner block.
fn data_id(inner: &mut Block) {
    if inner.name.as_deref() != Some("core/image") {
        return;
    }
    let Some(attrs) = inner.attrs.as_mut() else {
        return;
    };
    let given = |name| isset(lookup(attrs, name));
    if !given("data-id") && given("id") {
        let id = lookup(attrs, "id")
            .map(Value::to_php_string)
            .unwrap_or_default();
        attrs.push((
            Key::String(b"data-id".to_vec()),
            Value::String(esc_attr(&id).into_bytes()),
        ));
    }
}

/// `block_core_gallery_get_column_gap_value()`.
fn column_gap(gap: &Value) -> Vec<u8> {
    let gap = match gap {
        // `$gap['left'] ?? $fallback_gap`
        Value::Array(sides) => match lookup(sides, "left") {
            Some(Value::String(left)) => left.clone(),
            Some(Value::Null) | None => FALLBACK_GAP.as_bytes().to_vec(),
            Some(_) => Vec::new(),
        },
        Value::String(gap) => gap.clone(),
        _ => Vec::new(),
    };
    // Unsafe CSS is dropped for the fallback.
    let unsafe_css = gap.iter().any(|b| b"\\(&=}".contains(b)) || contains(&gap, b"/*");
    let gap = if unsafe_css && !hyscribe_phpser::is_empty_string(&gap) {
        Vec::new()
    } else if contains(&gap, b"var:preset|spacing|") {
        let slug = gap.rsplit(|b| *b == b'|').next().unwrap_or_default();
        format!(
            "var(--wp--preset--spacing--{})",
            kebab_case(&String::from_utf8_lossy(slug))
        )
        .into_bytes()
    } else {
        gap
    };
    match gap.as_slice() {
        b"" => FALLBACK_GAP.as_bytes().to_vec(),
        b"0" => b"0px".to_vec(),
        _ => gap,
    }
}

#[cfg(test)]
mod tests;
