// SPDX-License-Identifier: AGPL-3.0-or-later

//! `get_the_excerpt()`: a post's hand-written excerpt, or the one
//! `wp_trim_excerpt()` makes from its content.

use hyscribe_html::{TagProcessor, TextClass};
use hyscribe_kses::wp_strip_all_tags;
use hyscribe_model::Post;
use hyscribe_phpser::{Value, php_trim};

use crate::autop::wpautop;
use crate::blocks::{Block, parse_blocks};
use crate::content::{get_the_content, replace_insecure_home_url};
use crate::content_tags::wp_filter_content_tags;
use crate::core_blocks::{prepared, render};
use crate::formatting::{contains, convert_chars, wptexturize};
use crate::shortcode::strip_shortcodes;
use crate::shortcodes::Tags;
use crate::site::{Request, Site};
use crate::template::{Renderer, replace, site_smilies};
use crate::theme::Theme;

/// The blocks whose markup an excerpt keeps (`null` is HTML between
/// blocks), and those it looks inside.
const INNER_BLOCKS: [Option<&str>; 13] = [
    None,
    Some("core/freeform"),
    Some("core/heading"),
    Some("core/html"),
    Some("core/list"),
    Some("core/list-item"),
    Some("core/media-text"),
    Some("core/paragraph"),
    Some("core/preformatted"),
    Some("core/pullquote"),
    Some("core/quote"),
    Some("core/table"),
    Some("core/verse"),
];
const WRAPPER_BLOCKS: [&str; 4] = ["core/columns", "core/column", "core/group", "core/list"];

/// `excerpt_length` and `excerpt_more`.
pub(crate) const EXCERPT_LENGTH: i64 = 55;
pub(crate) const EXCERPT_MORE: &[u8] = b" [&hellip;]";

/// `get_the_excerpt( $post )` outside a page, as the admin's lists read it.
pub fn the_excerpt(theme: &Theme, site: &dyn Site, post: &Post) -> Vec<u8> {
    let request = Request::default();
    let mut renderer = Renderer::new(theme, site, &request);
    renderer.context.post_id = Some(post.id);
    renderer.get_the_excerpt(post)
}

impl Renderer<'_> {
    /// `get_the_excerpt()` for `post`, the loop's post.
    pub(crate) fn get_the_excerpt(&mut self, post: &Post) -> Vec<u8> {
        self.excerpt(post, EXCERPT_LENGTH, EXCERPT_MORE)
    }

    /// `apply_filters( 'the_excerpt', get_the_excerpt() )` for `post`, with
    /// `excerpt_length` as `length`.
    pub(crate) fn the_excerpt_filtered(&mut self, post: &Post, length: i64) -> Vec<u8> {
        let excerpt = self.excerpt(post, length, EXCERPT_MORE);
        let site = self.context.site;
        let excerpt = wptexturize(&excerpt, &Tags::now().all());
        let excerpt = convert_chars(&site_smilies(site, &excerpt));
        let excerpt = replace_insecure_home_url(site, &wpautop(&excerpt, true));
        wp_filter_content_tags(site, &self.context.loading, &excerpt)
    }

    /// `render_block_core_post_excerpt()`: the excerpt, which the block's
    /// own more link and length rule, made here for the block callback.
    pub(crate) fn post_excerpt(&mut self, block: &Block) -> Vec<u8> {
        let context = &self.context;
        let Some(post) = context.post() else {
            return Vec::new();
        };
        let name = "core/post-excerpt";
        let parsed = block.attrs.as_deref().unwrap_or_default();
        let has_more = prepared(name, parsed)
            .get_str("moreText")
            .is_some_and(|text| !text.is_empty());
        // The more link replaces `excerpt_more`; 101 words leave the block's
        // length to trim.
        let more = if has_more { &b""[..] } else { EXCERPT_MORE };
        let excerpt = self.excerpt(&post, 101, more);
        render(&self.context, name, parsed, &excerpt).unwrap_or_default()
    }

    /// `get_the_excerpt()` with `excerpt_length` and `excerpt_more` as given.
    pub(crate) fn excerpt(&mut self, post: &Post, length: i64, more: &[u8]) -> Vec<u8> {
        if !post.password.is_empty() {
            return b"There is no excerpt because this is a protected post.".to_vec();
        }
        // wp_trim_excerpt()
        if !php_trim(&post.excerpt).is_empty() {
            return post.excerpt.clone();
        }
        let content = get_the_content(self, post, false);
        let content = strip_shortcodes(&content, &Tags::now().all());
        let content = self.excerpt_remove_blocks(&content);
        let content = excerpt_remove_footnotes(&content);
        // Without `do_blocks()` and `wp_filter_content_tags()`, which
        // `wp_trim_excerpt()` takes off; PHP's `autoembed()` is left out.
        let content = self.apply_the_content(&content, &[10, 11, 20]);
        let content = replace(&content, b"]]>", b"]]&gt;");
        wp_trim_words(&content, length, more)
    }

    /// `excerpt_remove_blocks()`: the rendered blocks an excerpt can show.
    fn excerpt_remove_blocks(&mut self, content: &[u8]) -> Vec<u8> {
        if !contains(content, b"<!-- wp:") {
            return content.to_vec();
        }
        let mut out = Vec::new();
        for block in parse_blocks(content).iter().filter(|b| visible(b)) {
            let name = block.name.as_deref();
            if name.is_some_and(|n| WRAPPER_BLOCKS.contains(&n)) && !block.inner_blocks.is_empty() {
                out.extend(self.excerpt_inner_blocks(block));
                continue;
            }
            let plain = block.inner_blocks.iter().all(|inner| {
                INNER_BLOCKS.contains(&inner.name.as_deref()) && inner.inner_blocks.is_empty()
            });
            if allowed(name) && plain {
                out.extend(self.block(block));
            }
        }
        out
    }

    /// `_excerpt_render_inner_blocks()`.
    fn excerpt_inner_blocks(&mut self, parent: &Block) -> Vec<u8> {
        let mut out = Vec::new();
        for block in parent.inner_blocks.iter().filter(|b| visible(b)) {
            let name = block.name.as_deref();
            if !allowed(name) {
                continue;
            }
            if block.inner_blocks.is_empty() {
                out.extend(self.block(block));
            } else {
                out.extend(self.excerpt_inner_blocks(block));
            }
        }
        out
    }
}

/// `excerpt_allowed_blocks`: inner and wrapper blocks.
fn allowed(name: Option<&str>) -> bool {
    INNER_BLOCKS.contains(&name) || name.is_some_and(|n| WRAPPER_BLOCKS.contains(&n))
}

/// Not hidden with `metadata.blockVisibility` set to `false`.
pub(crate) fn visible(block: &Block) -> bool {
    let visibility = block
        .attrs
        .as_deref()
        .and_then(|attrs| hyscribe_phpser::lookup(attrs, "metadata"))
        .and_then(|metadata| metadata.get_str("blockVisibility"));
    visibility != Some(&Value::Bool(false))
}

/// The current tag's name when the token is a tag: `get_tag()`.
fn tag(processor: &TagProcessor) -> Option<Vec<u8>> {
    (processor.get_token_type().as_deref() == Some(b"#tag")).then(|| processor.get_tag())?
}

/// A whitespace only text node: `is_whitespace_text_node()`.
fn is_whitespace(processor: &mut TagProcessor) -> bool {
    processor.get_token_name().as_deref() == Some(b"#text")
        && processor.subdivide_text_appropriately()
        && processor.text_class() == TextClass::Whitespace
}

/// `excerpt_remove_footnotes()` of WordPress 7.2: the footnote markers
/// `<sup data-fn class><a href id>digits</a></sup>` go, with whitespace
/// allowed between the tags, found by the HTML tag processor.
fn excerpt_remove_footnotes(content: &[u8]) -> Vec<u8> {
    if !contains(content, b"data-fn") {
        return content.to_vec();
    }
    let mut processor = TagProcessor::new(content);
    let (mut output, mut at, mut reprocess) = (Vec::new(), 0, false);
    while reprocess || processor.next_token() {
        reprocess = false;
        if processor.is_tag_closer()
            || tag(&processor).as_deref() != Some(b"SUP")
            || processor.get_attribute(b"data-fn").is_none()
            || processor.get_attribute(b"class").is_none()
        {
            continue;
        }
        let opening = processor.token_start().unwrap_or_default();
        if !processor.next_token() {
            break;
        }
        if processor.get_token_name().as_deref() == Some(b"#text") {
            if !is_whitespace(&mut processor) {
                reprocess = true;
                continue;
            }
            processor.next_token();
        }
        if processor.is_tag_closer()
            || processor.get_token_name().as_deref() != Some(b"A")
            || processor.get_attribute(b"href").is_none()
            || processor.get_attribute(b"id").is_none()
        {
            reprocess = true;
            continue;
        }
        if !processor.next_token() || processor.get_token_name().as_deref() != Some(b"#text") {
            reprocess = true;
            continue;
        }
        let number = processor.get_modifiable_text();
        if number.is_empty() || !number.iter().all(u8::is_ascii_digit) {
            reprocess = true;
            continue;
        }
        if !processor.next_token()
            || processor.get_token_name().as_deref() != Some(b"A")
            || !processor.is_tag_closer()
        {
            reprocess = true;
            continue;
        }
        if !processor.next_token() {
            break;
        }
        if processor.get_token_name().as_deref() == Some(b"#text") {
            if !is_whitespace(&mut processor) {
                reprocess = true;
                continue;
            }
            processor.next_token();
        }
        if processor.get_token_name().as_deref() != Some(b"SUP") || !processor.is_tag_closer() {
            reprocess = true;
            continue;
        }
        output.extend_from_slice(content.get(at..opening).unwrap_or_default());
        at = processor.parsed_up_to();
    }
    if at == 0 {
        return content.to_vec();
    }
    output.extend_from_slice(content.get(at..).unwrap_or_default());
    output
}

/// `wp_trim_words( $text, $num_words, $more )` for a language that counts
/// words.
pub fn wp_trim_words(text: &[u8], num_words: i64, more: &[u8]) -> Vec<u8> {
    let text = wp_strip_all_tags(text, false);
    let words: Vec<&[u8]> = text
        .split(|b| matches!(b, b'\n' | b'\r' | b'\t' | b' '))
        .filter(|word| !word.is_empty())
        .collect();
    // A negative count splits everything, then always drops the last word.
    let kept = match usize::try_from(num_words) {
        Ok(n) => words.get(..n).filter(|_| words.len() > n),
        Err(_) => words.get(..words.len().saturating_sub(1)),
    };
    match kept {
        Some(kept) => [&kept.join(&b' ')[..], more].concat(),
        None => words.join(&b' '),
    }
}

#[cfg(test)]
mod tests;
