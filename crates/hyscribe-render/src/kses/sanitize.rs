// SPDX-License-Identifier: AGPL-3.0-or-later

//! `wp_sanitize_html_kses()`, the HTML API implementation of `wp_kses()`
//! that WordPress 7.2 runs unless the `wp_kses_force_legacy_parser` filter
//! asks for the legacy one (`wp-includes/kses.php`).
//!
//! The input is read once by the tag processor; every token is written
//! again from what it means, never copied from the input, except comments
//! that are not block delimiters, funky comments and attribute values that
//! sanitizing left as they were, whose character references are normalized.
//! Foreign content (SVG and MathML) is kept only while it is well formed and
//! nothing in it could make a browser leave it; otherwise the output stops
//! where the foreign content began.
//!
//! Block delimiters in comments are parsed and written again, their
//! attributes filtered by `filter_block_kses_value()`, which runs this
//! sanitizer on every string inside them. That recursion stops at
//! [`MAX_DEPTH`] levels, where a string becomes empty: PHP itself runs out
//! of stack long before any input could make it unbounded.

use std::collections::BTreeSet;

use hyscribe_html::{
    Attribute, CommentType, Namespace, TagProcessor, decode_attribute, is_void, normalize_newlines,
    read_character_reference, replace_nulls,
};
use hyscribe_kses::{ALLOWED_PROTOCOLS, safecss_filter_attr, wp_kses_bad_protocol};
use hyscribe_phpser::{Key, Value, json_decode_substitute, php_trim};

use super::{
    AllowedHtml, MAX_DEPTH, Rules, URI_ATTRIBUTES, binds_restricted_value, check_attr_val,
    filter_block_kses_array,
};
use crate::blocks::serialize_block_attributes;
use crate::formatting::find;

/// The special atomic elements: the HTML API reads their contents as text.
const SPECIAL_ATOMIC: [&[u8]; 8] = [
    b"IFRAME",
    b"NOEMBED",
    b"NOFRAMES",
    b"SCRIPT",
    b"STYLE",
    b"TEXTAREA",
    b"TITLE",
    b"XMP",
];

/// Start tags a browser processes in a template without choosing how the
/// template's contents are parsed.
const TEMPLATE_NEUTRAL: [&[u8]; 10] = [
    b"BASE",
    b"BASEFONT",
    b"BGSOUND",
    b"LINK",
    b"META",
    b"NOFRAMES",
    b"SCRIPT",
    b"STYLE",
    b"TEMPLATE",
    b"TITLE",
];

/// HTML start tags that end foreign content in a browser.
const BREAKS_OUT: [&[u8]; 44] = [
    b"B",
    b"BIG",
    b"BLOCKQUOTE",
    b"BODY",
    b"BR",
    b"CENTER",
    b"CODE",
    b"DD",
    b"DIV",
    b"DL",
    b"DT",
    b"EM",
    b"EMBED",
    b"H1",
    b"H2",
    b"H3",
    b"H4",
    b"H5",
    b"H6",
    b"HEAD",
    b"HR",
    b"I",
    b"IMG",
    b"LI",
    b"LISTING",
    b"MENU",
    b"META",
    b"NOBR",
    b"OL",
    b"P",
    b"PRE",
    b"RUBY",
    b"S",
    b"SMALL",
    b"SPAN",
    b"STRONG",
    b"STRIKE",
    b"SUB",
    b"SUP",
    b"TABLE",
    b"TT",
    b"U",
    b"UL",
    b"VAR",
];

/// `wp_sanitize_html_kses( $content, $allowed_html )` with the default
/// protocols; `depth` counts the block attribute strings it is inside.
pub(super) fn wp_sanitize_html_kses(
    content: &[u8],
    allowed: &AllowedHtml,
    upload_host: &[u8],
    depth: usize,
) -> Vec<u8> {
    if depth > MAX_DEPTH {
        return Vec::new();
    }
    // The C0 controls but NUL, tab, line feed and carriage return; the
    // `pre_kses` filters return early in this mode.
    let content: Vec<u8> = content
        .iter()
        .copied()
        .filter(|&b| !matches!(b, 0x01..=0x08 | 0x0b | 0x0c | 0x0e..=0x1f))
        .collect();
    Sanitizer {
        processor: TagProcessor::new(&content),
        html: &content,
        allowed,
        upload_host,
        depth,
        foreign_content_stack: Vec::new(),
        math_annotation_xml_depth: 0,
        template_column_groups: Vec::new(),
        inserts_special_atomic_elements: true,
    }
    .sanitize()
}

struct Sanitizer<'a> {
    processor: TagProcessor,
    html: &'a [u8],
    allowed: &'a AllowedHtml,
    upload_host: &'a [u8],
    depth: usize,
    /// The open foreign elements, outermost first.
    foreign_content_stack: Vec<Vec<u8>>,
    /// How many MathML `annotation-xml` elements are open.
    math_annotation_xml_depth: isize,
    /// For each open template: whether a browser parses its contents as a
    /// column group, `None` until its first written start tag decides.
    template_column_groups: Vec<Option<bool>>,
    /// Whether the tokenizer was told the current token's special atomic
    /// elements are inserted.
    inserts_special_atomic_elements: bool,
}

/// What the loop does after a token.
enum Flow {
    Next,
    Stop,
}

impl Sanitizer<'_> {
    /// `next_token()`: special atomic elements are not inserted in a
    /// template parsed as a column group.
    fn next_token(&mut self) -> bool {
        self.inserts_special_atomic_elements =
            !matches!(self.template_column_groups.last(), Some(Some(true)));
        self.processor
            .set_inserts_special_atomic_elements(self.inserts_special_atomic_elements);
        self.processor.next_token()
    }

    /// `note_written_start_tag()`.
    fn note_written_start_tag(&mut self, name: &[u8], namespace: Namespace) {
        let Some(last) = self.template_column_groups.last_mut() else {
            return;
        };
        if last.is_some() || namespace == Namespace::Html && TEMPLATE_NEUTRAL.contains(&name) {
            return;
        }
        *last = Some(namespace == Namespace::Html && name == b"COL");
    }

    /// `could_escape_foreign_content()` for the current tag.
    fn could_escape_foreign_content(&mut self, in_mathml_text: bool, in_svg_html: bool) -> bool {
        let p = &mut self.processor;
        let name = p.get_token_name().unwrap_or_default();
        let is_closer = p.is_tag_closer();
        let namespace = p.get_namespace();
        let self_closing = !is_closer && p.has_self_closing_flag();
        if !is_closer && in_svg_html {
            return true;
        }
        if !is_closer && in_mathml_text {
            return !(self_closing && matches!(name.as_slice(), b"MGLYPH" | b"MALIGNMARK"));
        }
        if !is_closer
            && name == b"FONT"
            && [&b"color"[..], b"face", b"size"]
                .iter()
                .any(|attribute| p.get_attribute(attribute).is_some())
        {
            return true;
        }
        if !is_closer && BREAKS_OUT.contains(&name.as_slice())
            || is_closer && matches!(name.as_slice(), b"BR" | b"P")
        {
            return true;
        }
        if namespace == Namespace::Math && !is_closer && !self_closing {
            if name == b"ANNOTATION-XML"
                && let Some(Attribute::Value(encoding)) = p.get_attribute(b"encoding")
                && (encoding.eq_ignore_ascii_case(b"text/html")
                    || encoding.eq_ignore_ascii_case(b"application/xhtml+xml"))
            {
                return true;
            }
            if name == b"SVG" && self.math_annotation_xml_depth > 0 {
                return true;
            }
        }
        false
    }

    /// `sanitize()`.
    fn sanitize(mut self) -> Vec<u8> {
        let mut out = Output::default();
        while self.next_token() {
            if let Flow::Stop = self.token(&mut out) {
                break;
            }
        }
        let mut sanitized = out.output;
        sanitized.truncate(out.foreign_content_starts_at);
        if self.allowed.0.contains_key(&b"template"[..]) {
            for _ in 0..self.template_column_groups.len() {
                sanitized.extend_from_slice(b"</template>");
            }
        }
        for name in &out.foreign_closed_blocks {
            sanitized.extend_from_slice(&block_closer(name));
        }
        for (name, at) in out.open_blocks.iter().rev() {
            if *at < out.foreign_content_starts_at {
                sanitized.extend_from_slice(&block_closer(name));
            }
        }
        sanitized
    }

    /// One token of the loop.
    fn token(&mut self, out: &mut Output) -> Flow {
        let p = &self.processor;
        let token_name = p.get_token_name().unwrap_or_default();
        let token_type = p.get_token_type().unwrap_or_default();
        let mut namespace = p.get_namespace();
        let is_closer = p.is_tag_closer();
        let (here_start, here_length) = p.current_span().unwrap_or_default();
        let html = namespace == Namespace::Html;

        if !is_closer && html && matches!(token_name.as_slice(), b"PRE" | b"LISTING") {
            out.input_special_newline_at = Some(here_start + here_length);
        }
        // NOSCRIPT parses differently with scripting on or off.
        if token_name == b"NOSCRIPT" && !is_closer {
            return Flow::Stop;
        }
        if token_name == b"FRAMESET" && html {
            return Flow::Next;
        }
        if token_name == b"PLAINTEXT" && html && !is_closer {
            if !self.template_column_groups.is_empty()
                && !self.allowed.0.contains_key(&b"template"[..])
            {
                return Flow::Stop;
            }
            let text = self
                .html
                .get(here_start + here_length..)
                .unwrap_or_default();
            if Some(out.output.len()) == out.special_newline_at
                && matches!(text.first(), Some(b'\n' | b'\r'))
            {
                out.output.push(b'\n');
            }
            out.output.extend(plaintext(text));
            return Flow::Stop;
        }

        let in_text_integration_point =
            out.in_mathml_text_integration_point || !is_closer && out.in_svg_html_integration_point;
        let text = if token_type == b"#text" {
            Vec::new()
        } else {
            self.processor.get_modifiable_text()
        };

        let is_svg_or_math = matches!(token_name.as_slice(), b"MATH" | b"SVG");
        let has_self_closing_flag = !is_closer && self.processor.has_self_closing_flag();
        if is_svg_or_math && !is_closer && html {
            self.processor
                .change_parsing_namespace(if token_name == b"MATH" {
                    Namespace::Math
                } else {
                    Namespace::Svg
                });
            namespace = self.processor.get_namespace();
        }

        if namespace != Namespace::Html && token_type == b"#tag" {
            if is_closer {
                let open = self.foreign_content_stack.pop();
                if open.as_deref() != Some(token_name.as_slice()) {
                    return Flow::Stop;
                }
                if namespace == Namespace::Math && token_name == b"ANNOTATION-XML" {
                    self.math_annotation_xml_depth -= 1;
                }
                if self.foreign_content_stack.is_empty() {
                    out.foreign_content_starts_at = usize::MAX;
                }
            } else {
                if self.foreign_content_stack.is_empty() {
                    out.foreign_content_starts_at = out.output.len();
                }
                self.foreign_content_stack.push(token_name.clone());
                if namespace == Namespace::Math && token_name == b"ANNOTATION-XML" {
                    self.math_annotation_xml_depth += 1;
                }
            }
        }

        if token_name == b"TEMPLATE" && namespace == Namespace::Html && !is_closer {
            self.template_column_groups.push(None);
        }

        let skip_token = !self.template_column_groups.is_empty()
            && !self.allowed.0.contains_key(&b"template"[..])
            || self
                .foreign_content_stack
                .first()
                .is_some_and(|outer| !self.allowed.0.contains_key(&outer.to_ascii_lowercase()));

        match token_type.as_slice() {
            b"#text" => {
                if !skip_token {
                    self.text(
                        out,
                        here_start,
                        here_length,
                        namespace == Namespace::Html || in_text_integration_point,
                    );
                }
            }
            b"#funky-comment" => {
                if !skip_token && !text.contains(&b'<') {
                    out.output.extend_from_slice(
                        self.html
                            .get(here_start..here_start + here_length)
                            .unwrap_or_default(),
                    );
                }
            }
            b"#comment" => {
                if !skip_token {
                    self.comment(out, text, namespace, here_start, here_length);
                }
            }
            b"#cdata-section" => {
                if !skip_token {
                    out.output.extend(escape_text(&text));
                }
            }
            b"#tag" => {
                if namespace != Namespace::Html
                    && self.could_escape_foreign_content(
                        out.in_mathml_text_integration_point,
                        out.in_svg_html_integration_point,
                    )
                {
                    return Flow::Stop;
                }
                if !skip_token {
                    self.tag(
                        out,
                        &token_name,
                        namespace,
                        is_closer,
                        has_self_closing_flag,
                        text,
                    );
                }
            }
            // Doctypes, `</>` and processing instructions are dropped.
            _ => {}
        }

        // Back to HTML once the foreign content closes.
        if namespace != Namespace::Html {
            if has_self_closing_flag {
                self.foreign_content_stack.pop();
                if namespace == Namespace::Math && token_name == b"ANNOTATION-XML" {
                    self.math_annotation_xml_depth -= 1;
                }
            }
            if self.foreign_content_stack.is_empty() {
                out.in_mathml_text_integration_point = false;
                out.in_svg_html_integration_point = false;
                self.processor.change_parsing_namespace(Namespace::Html);
                out.foreign_content_starts_at = usize::MAX;
                out.foreign_closed_blocks.clear();
            } else if token_type == b"#tag" && !has_self_closing_flag {
                match token_name.as_slice() {
                    b"MI" | b"MN" | b"MO" | b"MS" | b"MTEXT" => {
                        out.in_mathml_text_integration_point =
                            !is_closer && namespace == Namespace::Math;
                    }
                    b"DESC" | b"FOREIGNOBJECT" | b"TITLE" => {
                        out.in_svg_html_integration_point =
                            !is_closer && namespace == Namespace::Svg;
                    }
                    _ => {}
                }
            }
        }

        if token_name == b"TEMPLATE"
            && !self.template_column_groups.is_empty()
            && is_closer
            && namespace == Namespace::Html
        {
            self.template_column_groups.pop();
        }
        Flow::Next
    }

    /// A text node: references normalized, syntax escaped, the newline a
    /// `<pre>` or `<listing>` swallows kept where the output needs it.
    fn text(&self, out: &mut Output, start: usize, length: usize, drops_nulls: bool) {
        let normalized = normalize_text(false, self.html, start, length);
        let mut text = normalize_newlines(&normalized);
        let mut special_newline = b"\n".to_vec();
        if Some(start) == out.input_special_newline_at {
            let (first, length) = first_character(&text);
            if first.as_deref() == Some(b"\n") {
                special_newline = text.get(..length).unwrap_or_default().to_vec();
                text.drain(..length.min(text.len()));
            }
        }
        let text = if drops_nulls {
            text.into_iter().filter(|&b| b != 0).collect()
        } else {
            replace_nulls(&text)
        };
        if Some(out.output.len()) == out.special_newline_at && !text.is_empty() {
            let (first, _) = first_character(&text);
            if matches!(
                first.as_deref().and_then(<[u8]>::first),
                Some(b'\r' | b'\n')
            ) {
                out.output.extend_from_slice(&special_newline);
            }
        }
        out.output.extend(text);
    }

    /// A comment: only normative ones stay, block delimiters written again
    /// with their attributes filtered.
    fn comment(
        &mut self,
        out: &mut Output,
        mut text: Vec<u8>,
        namespace: Namespace,
        start: usize,
        length: usize,
    ) {
        if self.processor.get_comment_type() != Some(CommentType::HtmlComment) {
            return;
        }
        let comment = self.html.get(start..start + length).unwrap_or_default();
        // `<!-- ... --!>` is incorrectly closed.
        if comment.len() >= 2 && comment.get(comment.len() - 2) == Some(&b'!') {
            return;
        }
        if let Some(delimiter) = find_delimiter(comment).filter(|d| d.opening_at == 0) {
            let block_type = delimiter.block_type(comment);
            let implicit = block_type
                .strip_prefix(b"core/")
                .unwrap_or(&block_type)
                .to_vec();
            match delimiter.kind {
                Kind::Opener => out.open_blocks.push((implicit.clone(), out.output.len())),
                Kind::Closer => {
                    let Some((closed, at)) = out.open_blocks.pop() else {
                        return;
                    };
                    if namespace != Namespace::Html && at < out.foreign_content_starts_at {
                        out.foreign_closed_blocks.push(closed);
                    }
                }
                Kind::Void => {}
            }
            text = match delimiter.kind {
                Kind::Closer => [&b" /wp:"[..], &implicit, b" "].concat(),
                kind => {
                    let voider: &[u8] = if kind == Kind::Void { b"/" } else { b"" };
                    let attributes = delimiter
                        .attributes(comment)
                        .map(|attributes| self.filter_block_attributes(&attributes, &block_type));
                    match attributes {
                        Some(attributes) if !attributes.is_empty() => [
                            &b" wp:"[..],
                            &implicit,
                            b" ",
                            &serialize_block_attributes(&attributes),
                            b" ",
                            voider,
                        ]
                        .concat(),
                        _ => [&b" wp:"[..], &implicit, b" ", voider].concat(),
                    }
                }
            };
        }
        out.output.extend_from_slice(b"<!--");
        for &b in &text {
            if b == b'<' {
                out.output.extend_from_slice(b"&lt;");
            } else {
                out.output.push(b);
            }
        }
        out.output.extend_from_slice(b"-->");
    }

    /// `filter_block_kses_value()` over a delimiter's attributes, each
    /// string sanitized one level deeper.
    fn filter_block_attributes(
        &self,
        attributes: &[(Key, Value)],
        block_type: &[u8],
    ) -> Vec<(Key, Value)> {
        let (allowed, upload_host, depth) = (self.allowed, self.upload_host, self.depth + 1);
        filter_block_kses_array(
            attributes,
            block_type == b"core/template-part",
            allowed,
            &mut |text| wp_sanitize_html_kses(text, allowed, upload_host, depth),
        )
    }

    /// An allowed element's tag, written again with its allowed attributes.
    fn tag(
        &mut self,
        out: &mut Output,
        token_name: &[u8],
        namespace: Namespace,
        is_closer: bool,
        has_self_closing_flag: bool,
        text: Vec<u8>,
    ) {
        let tag_name = token_name.to_ascii_lowercase();
        let Some(element) = self.allowed.0.get(&tag_name) else {
            return;
        };
        if is_closer {
            out.output.extend_from_slice(b"</");
            out.output.extend_from_slice(&tag_name);
            out.output.push(b'>');
            return;
        }
        let html = namespace == Namespace::Html;
        let special = html && SPECIAL_ATOMIC.contains(&token_name);
        // A browser ignores this start tag; its contents were read as markup.
        if special && !self.inserts_special_atomic_elements {
            return;
        }
        let expects_closer = !if html {
            is_void(token_name) || special
        } else {
            has_self_closing_flag
        };
        let self_closer: &[u8] = if !html && has_self_closing_flag {
            b" /"
        } else {
            b""
        };

        let mut required: BTreeSet<&[u8]> = element
            .iter()
            .filter(|(_, rules)| rules.required())
            .map(|(name, _)| name.as_slice())
            .collect();
        let data_star = element.get(&b"data-*"[..]).filter(|rules| rules.truthy);
        let mut written: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        let names = self
            .processor
            .get_attribute_names_with_prefix(b"")
            .unwrap_or_default();
        for name in names {
            let rules = match element.get(&name) {
                Some(rules) if rules.usable => rules,
                _ => match data_star {
                    Some(rules) if is_data_name(&name) => rules,
                    _ => continue,
                },
            };
            if name.starts_with(b"data-wp-bind--") && binds_restricted_value(&name, element) {
                continue;
            }
            if let Some(attribute) = self.attribute(&name, rules) {
                if let Some(required_name) = required.iter().copied().find(|r| *r == name) {
                    required.remove(required_name);
                }
                written.push((name, attribute));
            }
        }

        let needs_special_newline = html && matches!(token_name, b"PRE" | b"LISTING");
        if !required.is_empty() {
            if !expects_closer {
                return;
            }
            out.output.push(b'<');
            out.output.extend_from_slice(&tag_name);
            out.output.push(b'>');
        } else {
            // The tag processor writes new attributes in the order of their text.
            written.sort_by(|a, b| a.1.cmp(&b.1));
            out.output.push(b'<');
            out.output.extend_from_slice(&tag_name);
            for (_, attribute) in &written {
                out.output.extend_from_slice(attribute);
            }
            out.output.extend_from_slice(self_closer);
            out.output.push(b'>');
            if special {
                let contents = self.special_contents(token_name, text, &written);
                out.output.extend(contents);
                out.output.extend_from_slice(b"</");
                out.output.extend_from_slice(&tag_name);
                out.output.push(b'>');
            }
        }
        self.note_written_start_tag(token_name, namespace);
        if needs_special_newline {
            out.special_newline_at = Some(out.output.len());
        }
    }

    /// The attribute `name` as written again (with its leading space), or
    /// `None` when its value fails sanitizing or its policy.
    fn attribute(&mut self, name: &[u8], rules: &Rules) -> Option<Vec<u8>> {
        let raw = self.processor.get_attribute(name);
        let raw_is_true = raw == Some(Attribute::True);
        let raw_value = match raw {
            Some(Attribute::Value(value)) => Some(value),
            _ => None,
        };
        let given_value = raw_value.clone().unwrap_or_default();
        let mut value = given_value.clone();
        if name == b"style" {
            raw_value.as_ref()?;
            value = safecss_filter_attr(&value);
            if php_trim(&value).is_empty() {
                return None;
            }
        }
        if URI_ATTRIBUTES.contains(&name) {
            value = wp_kses_bad_protocol(&value, &ALLOWED_PROTOCOLS);
        }
        if !rules
            .checks
            .iter()
            .all(|check| check_attr_val(check, &value, raw_is_true, self.upload_host))
        {
            return None;
        }
        if !valid_attribute_name(name) {
            return None;
        }
        if raw_is_true && value.is_empty() {
            return Some([&b" "[..], name].concat());
        }
        // An unchanged value keeps as much of its own escaping as it can.
        let kept = if raw_value.is_some() && given_value == value {
            self.original_escaping(name)
        } else {
            None
        };
        let escaped = kept.unwrap_or_else(|| escape_attribute(&value));
        Some([&b" "[..], name, b"=\"", &escaped, b"\""].concat())
    }

    /// The attribute's quoted value as written in the input, references
    /// normalized; `None` for an unquoted one.
    fn original_escaping(&self, name: &[u8]) -> Option<Vec<u8>> {
        let (start, length) = self.processor.attribute_span(name)?;
        let end = start + length;
        let html = self.html;
        // The assignment follows the first `=` past the name's first byte.
        let equals_at = html
            .get(start + 1..end)
            .unwrap_or_default()
            .iter()
            .position(|&b| b == b'=')
            .map_or(end, |i| start + 1 + i);
        let last = *html.get(end.checked_sub(1)?)?;
        if equals_at >= end || !matches!(last, b'"' | b'\'') {
            return None;
        }
        let quoting_at = equals_at
            + 1
            + html
                .get(equals_at + 1..end)
                .unwrap_or_default()
                .iter()
                .take_while(|b| matches!(b, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n'))
                .count();
        if html.get(quoting_at) != Some(&last) {
            return None;
        }
        let inner = normalize_text(true, html, quoting_at + 1, end - quoting_at - 2);
        Some(replace_nulls(&normalize_newlines(&inner)))
    }

    /// What a special atomic element holds once written again.
    fn special_contents(
        &self,
        token_name: &[u8],
        text: Vec<u8>,
        written: &[(Vec<u8>, Vec<u8>)],
    ) -> Vec<u8> {
        match token_name {
            // Its contents never show; none are kept.
            b"IFRAME" => Vec::new(),
            b"TEXTAREA" | b"TITLE" => {
                let (start, length) = self.processor.modifiable_text_span();
                let normalized = normalize_text(false, self.html, start, length);
                let mut out = Vec::with_capacity(normalized.len());
                for &b in &normalized {
                    match b {
                        0 => out.extend_from_slice("\u{FFFD}".as_bytes()),
                        b'\r' => out.extend_from_slice(b"&#xD;"),
                        _ => out.push(b),
                    }
                }
                out
            }
            // Obsolete and never unescaped: angle brackets become U+27E8 and U+27E9.
            b"NOEMBED" | b"NOFRAMES" | b"XMP" => {
                let mut out = Vec::with_capacity(text.len());
                for &b in &text {
                    match b {
                        b'<' => out.extend_from_slice("\u{27E8}".as_bytes()),
                        b'>' => out.extend_from_slice("\u{27E9}".as_bytes()),
                        _ => out.push(b),
                    }
                }
                out
            }
            _ if find_delimiter(&text).is_some() => Vec::new(),
            b"SCRIPT" => script_text(text, written),
            _ => style_text(&text),
        }
    }
}

/// The state `sanitize()` keeps in its locals.
struct Output {
    output: Vec<u8>,
    /// Where a text node right after a `<pre>` or `<listing>` in the input starts.
    input_special_newline_at: Option<usize>,
    /// The output's length right after a `<pre>` or `<listing>` written.
    special_newline_at: Option<usize>,
    /// Where the output's open foreign content began.
    foreign_content_starts_at: usize,
    /// Open blocks and where the output stood when each opened.
    open_blocks: Vec<(Vec<u8>, usize)>,
    /// Blocks closed inside foreign content that opened before it.
    foreign_closed_blocks: Vec<Vec<u8>>,
    in_mathml_text_integration_point: bool,
    in_svg_html_integration_point: bool,
}

impl Default for Output {
    fn default() -> Output {
        Output {
            output: Vec::new(),
            input_special_newline_at: None,
            special_newline_at: None,
            foreign_content_starts_at: usize::MAX,
            open_blocks: Vec::new(),
            foreign_closed_blocks: Vec::new(),
            in_mathml_text_integration_point: false,
            in_svg_html_integration_point: false,
        }
    }
}

fn block_closer(name: &[u8]) -> Vec<u8> {
    [&b"<!-- /wp:"[..], name, b" -->"].concat()
}

/// `/^data-[a-z0-9_-]+$/` over a lower case attribute name.
pub(super) fn is_data_name(name: &[u8]) -> bool {
    name.strip_prefix(b"data-").is_some_and(|suffix| {
        !suffix.is_empty()
            && suffix
                .iter()
                .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    })
}

/// A name `set_attribute()` accepts: no syntax characters, controls or
/// Unicode noncharacters.
fn valid_attribute_name(name: &[u8]) -> bool {
    let mut probe = TagProcessor::new(b"<a>");
    probe.next_tag(None, None);
    probe.set_boolean_attribute(name)
}

/// The first character of `text` as `read_character_reference()` sees a
/// reference there, and its length.
fn first_character(text: &[u8]) -> (Option<Vec<u8>>, usize) {
    match text.first() {
        None => (Some(Vec::new()), 1),
        Some(b'&') => match read_character_reference(text, 0, false) {
            Some((decoded, length)) => (Some(decoded), length),
            None => (None, 1),
        },
        Some(&b) => (Some(vec![b]), 1),
    }
}

/// Text written as escaped character data: NUL as U+FFFD, `<`, `&` and `>`
/// as references.
fn escape_text(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for &b in text {
        match b {
            0 => out.extend_from_slice("\u{FFFD}".as_bytes()),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'&' => out.extend_from_slice(b"&amp;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            _ => out.push(b),
        }
    }
    out
}

/// What follows a `<plaintext>`: escaped text with newlines normalized.
fn plaintext(text: &[u8]) -> Vec<u8> {
    escape_text(&normalize_newlines(text))
}

/// A changed attribute value, escaped.
fn escape_attribute(value: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(value.len());
    for &b in value {
        match b {
            b'\r' => out.extend_from_slice(b"&#xD;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b'\'' => out.extend_from_slice(b"&apos;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'&' => out.extend_from_slice(b"&amp;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'[' => out.extend_from_slice(b"&#x5B;"),
            b']' => out.extend_from_slice(b"&#x5D;"),
            _ => out.push(b),
        }
    }
    out
}

/// `normalize_text()`: the `length` bytes of `html` at `start` with their
/// character references normalized, an unescaped `&` escaped, and `<` and
/// `>` (in an attribute also both quotes) as references.
fn normalize_text(attribute: bool, html: &[u8], start: usize, length: usize) -> Vec<u8> {
    let end = start + length;
    let mut output = Vec::new();
    let mut at = start;
    let mut was_at = start;
    let slice = |from: usize, to: usize| html.get(from..to).unwrap_or_default();
    while at < end {
        let Some(next_at) = slice(at, end)
            .iter()
            .position(|&b| b == b'&')
            .map(|i| at + i)
        else {
            break;
        };
        let decoded = read_character_reference(html, next_at, attribute);
        let remaining = end - next_at;
        // A reference running past the span, or one a following byte could
        // decide, is normalized from the span alone.
        let runs_past = match &decoded {
            Some((_, ref_length)) => *ref_length > remaining,
            None => attribute && remaining <= 7,
        };
        if end < html.len() && runs_past {
            output.extend_from_slice(slice(was_at, next_at));
            output.extend(normalize_text(attribute, slice(next_at, end), 0, remaining));
            was_at = end;
            break;
        }
        let Some((decoded, ref_length)) = decoded else {
            output.extend_from_slice(slice(was_at, next_at));
            output.extend_from_slice(b"&amp;");
            at = next_at + 1;
            was_at = at;
            continue;
        };
        let has_semicolon = html.get(next_at + ref_length - 1) == Some(&b';');
        if html.get(next_at + 1) == Some(&b'#') {
            let digits_end = next_at + ref_length - usize::from(has_semicolon);
            let sigil = html.get(next_at + 2).copied();
            let is_hex = matches!(sigil, Some(b'x' | b'X'));
            let digits_at = next_at + if is_hex { 3 } else { 2 };
            let zero_count = slice(digits_at, digits_end)
                .iter()
                .take_while(|&&b| b == b'0')
                .count();
            let digits = slice(digits_at + zero_count, digits_end);
            let has_no_lowers = !digits.iter().any(|b| matches!(b, b'a'..=b'f'));
            // Only a reference that means U+FFFD keeps its digits.
            let needle: &[u8] = if is_hex { b"FFFD" } else { b"65533" };
            let means_replacement = digits.len() <= needle.len()
                && digits.eq_ignore_ascii_case(needle.get(..digits.len()).unwrap_or_default());
            if decoded == "\u{FFFD}".as_bytes() && (digits.is_empty() || !means_replacement) {
                output.extend_from_slice(slice(was_at, next_at));
                output.extend_from_slice(&decoded);
                at = next_at + ref_length;
                was_at = at;
                continue;
            }
            if zero_count == 0 && has_semicolon && (!is_hex || sigil == Some(b'x') && has_no_lowers)
            {
                at = next_at + ref_length;
                continue;
            }
            output.extend_from_slice(slice(was_at, next_at));
            output.extend_from_slice(b"&#");
            if is_hex {
                output.push(b'x');
            }
            output.extend(digits.to_ascii_uppercase());
            output.push(b';');
            at = next_at + ref_length;
            was_at = at;
            continue;
        }
        if has_semicolon {
            at = next_at + ref_length;
            continue;
        }
        output.extend_from_slice(slice(was_at, next_at + ref_length));
        output.push(b';');
        at = next_at + ref_length;
        was_at = at;
    }
    if was_at == start {
        output = slice(start, end).to_vec();
    } else if was_at < end {
        output.extend_from_slice(slice(was_at, end));
    }
    let mut escaped = Vec::with_capacity(output.len());
    for b in output {
        match b {
            b'<' => escaped.extend_from_slice(b"&lt;"),
            b'>' => escaped.extend_from_slice(b"&gt;"),
            b'"' if attribute => escaped.extend_from_slice(b"&quot;"),
            b'\'' if attribute => escaped.extend_from_slice(b"&apos;"),
            _ => escaped.push(b),
        }
    }
    escaped
}

/// A `<script>`'s text as `set_modifiable_text()` takes it: escaped for a
/// script or JSON type, refused (empty) when another type holds a script
/// tag.
fn script_text(text: Vec<u8>, written: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let enqueued = |name: &[u8]| -> Option<Attribute> {
        let (_, text) = written.iter().find(|(n, _)| n == name)?;
        Some(match text.iter().position(|&b| b == b'=') {
            Some(equals_at) => Attribute::Value(decode_attribute(
                text.get(equals_at + 2..text.len() - 1).unwrap_or_default(),
            )),
            None => Attribute::True,
        })
    };
    let executable = match (enqueued(b"type"), enqueued(b"language")) {
        (Some(Attribute::True), _) => true,
        (Some(Attribute::Value(t)), _) if t.is_empty() => true,
        (None, None | Some(Attribute::True)) => true,
        (None, Some(Attribute::Value(l))) if l.is_empty() => true,
        (Some(Attribute::Value(t)), _) => script_type(php_trim_html(&t)),
        (None, Some(Attribute::Value(l))) => script_type(&[&b"text/"[..], &l].concat()),
    };
    if executable {
        return escape_javascript_script_contents(&text);
    }
    if has_script_tag(&text) {
        return Vec::new();
    }
    text
}

/// `trim( $type, " \t\f\r\n" )`.
fn php_trim_html(text: &[u8]) -> &[u8] {
    let space = |b: &u8| matches!(b, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n');
    let start = text.iter().position(|b| !space(b)).unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|b| !space(b))
        .map_or(start, |i| i + 1);
    text.get(start..end).unwrap_or_default()
}

/// Whether `get_script_content_type()` names JavaScript or JSON.
fn script_type(type_string: &[u8]) -> bool {
    matches!(
        type_string.to_ascii_lowercase().as_slice(),
        b"application/ecmascript"
            | b"application/javascript"
            | b"application/x-ecmascript"
            | b"application/x-javascript"
            | b"text/ecmascript"
            | b"text/javascript"
            | b"text/javascript1.0"
            | b"text/javascript1.1"
            | b"text/javascript1.2"
            | b"text/javascript1.3"
            | b"text/javascript1.4"
            | b"text/javascript1.5"
            | b"text/jscript"
            | b"text/livescript"
            | b"text/x-ecmascript"
            | b"text/x-javascript"
            | b"module"
            | b"importmap"
            | b"speculationrules"
            | b"application/json"
            | b"text/json"
    )
}

/// `~</?script[ \t\f\r\n/>]~i`.
fn has_script_tag(text: &[u8]) -> bool {
    text.iter().enumerate().any(|(at, &b)| {
        if b != b'<' {
            return false;
        }
        let name_at = at + 1 + usize::from(text.get(at + 1) == Some(&b'/'));
        text.get(name_at..name_at + 6)
            .is_some_and(|name| name.eq_ignore_ascii_case(b"script"))
            && matches!(
                text.get(name_at + 6),
                Some(b' ' | b'\t' | b'\x0c' | b'\r' | b'\n' | b'/' | b'>')
            )
    })
}

/// `escape_javascript_script_contents()`: the `s` of every script tag name
/// as `s` (`S` for `S`).
fn escape_javascript_script_contents(source: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(source.len());
    let mut at = 0;
    let mut was_at = 0;
    while let Some(tag_at) = source
        .get(at..)
        .and_then(|rest| rest.iter().position(|&b| b == b'<'))
        .map(|i| at + i)
    {
        let name_at = tag_at + 1 + usize::from(source.get(tag_at + 1) == Some(&b'/'));
        let named = source
            .get(name_at..name_at + 6)
            .is_some_and(|name| name.eq_ignore_ascii_case(b"script"));
        if !named {
            at = tag_at + 1;
            continue;
        }
        if !matches!(
            source.get(name_at + 6),
            Some(b' ' | b'\t' | b'\x0c' | b'\r' | b'\n' | b'/' | b'>')
        ) {
            at = name_at + 6;
            continue;
        }
        out.extend_from_slice(source.get(was_at..name_at).unwrap_or_default());
        out.extend_from_slice(if source.get(name_at) == Some(&b's') {
            b"\\u0073"
        } else {
            b"\\u0053"
        });
        was_at = name_at + 1;
        at = name_at + 7;
    }
    out.extend_from_slice(source.get(was_at..).unwrap_or_default());
    out
}

/// A `<style>`'s text: each `</style` as `\3c\2f` and its name.
fn style_text(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let name = text.get(at + 2..at + 7).unwrap_or_default();
        if text.get(at..at + 2) == Some(b"</") && name.eq_ignore_ascii_case(b"style") {
            out.extend_from_slice(b"\\3c\\2f");
            out.extend_from_slice(name);
            at += 7;
        } else {
            out.extend_from_slice(text.get(at..=at).unwrap_or_default());
            at += 1;
        }
    }
    out
}

/// A block delimiter's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Opener,
    Closer,
    Void,
}

/// A block comment delimiter `WP_Block_Processor` matched.
#[derive(Debug)]
struct Delimiter {
    opening_at: usize,
    namespace_at: usize,
    name_end: usize,
    json_at: usize,
    json_length: usize,
    kind: Kind,
}

impl Delimiter {
    /// `get_block_type()`: the name, `core/` added when it has no namespace.
    fn block_type(&self, text: &[u8]) -> Vec<u8> {
        let name = text
            .get(self.namespace_at..self.name_end)
            .unwrap_or_default();
        if name.contains(&b'/') {
            name.to_vec()
        } else {
            [&b"core/"[..], name].concat()
        }
    }

    /// `allocate_and_return_parsed_attributes()`.
    fn attributes(&self, text: &[u8]) -> Option<Vec<(Key, Value)>> {
        if self.kind == Kind::Closer || self.json_length == 0 {
            return None;
        }
        let json = text.get(self.json_at..self.json_at + self.json_length)?;
        match json_decode_substitute(json)? {
            Value::Array(entries) => Some(entries),
            _ => None,
        }
    }
}

const BLOCK_NAME: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789-_";

fn is_block_space(b: &u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\x0c' | b'\r' | b'\n')
}

fn span_of(text: &[u8], at: usize, accept: impl Fn(&u8) -> bool) -> usize {
    text.get(at..)
        .unwrap_or_default()
        .iter()
        .take_while(|b| accept(b))
        .count()
}

/// `WP_Block_Processor::find_html_comment_end()`.
fn html_comment_end(text: &[u8], start: usize, end: usize) -> usize {
    let dashes = span_of(text, start + 2, |&b| b == b'-');
    if start + 2 + dashes < end && text.get(start + 2 + dashes) == Some(&b'>') {
        return start + 2 + dashes + 1;
    }
    let mut now_at = start + 4;
    while now_at < end {
        let Some(dashes_at) = find(text, now_at, b"--") else {
            return end;
        };
        let mut closer_at = dashes_at + 2 + span_of(text, dashes_at + 2, |&b| b == b'-');
        if closer_at < end && text.get(closer_at) == Some(&b'!') {
            closer_at += 1;
        }
        if closer_at < end && text.get(closer_at) == Some(&b'>') {
            return closer_at + 1;
        }
        now_at = closer_at;
    }
    end
}

/// The first block delimiter `WP_Block_Processor` finds in `text`, or
/// `None` when there is none before the end or before input it cannot
/// finish reading.
fn find_delimiter(text: &[u8]) -> Option<Delimiter> {
    let end = text.len();
    let at_byte = |i: usize| text.get(i).copied();
    let mut at = 0;
    while at < end {
        let opening_at = find(text, at, b"<!--")?;
        let whitespace_at = opening_at + 4;
        if whitespace_at >= end {
            return None;
        }
        let whitespace = span_of(text, whitespace_at, is_block_space);
        let mut prefix_at = whitespace_at + whitespace;
        if prefix_at >= end {
            return None;
        }
        if whitespace == 0 {
            at = html_comment_end(text, opening_at, end);
            continue;
        }
        let has_closer = at_byte(prefix_at) == Some(b'/');
        prefix_at += usize::from(has_closer);
        if prefix_at < end && text.get(prefix_at..prefix_at + 3) != Some(b"wp:") {
            if prefix_at + 2 >= end && text.ends_with(b"wp")
                || prefix_at + 1 >= end && text.ends_with(b"w")
            {
                return None;
            }
            at = html_comment_end(text, opening_at, end);
            continue;
        }
        let namespace_at = prefix_at + 3;
        if namespace_at >= end {
            return None;
        }
        if !at_byte(namespace_at).is_some_and(|b| b.is_ascii_lowercase()) {
            at = html_comment_end(text, opening_at, end);
            continue;
        }
        let namespace_length = 1 + span_of(text, namespace_at + 1, |b| BLOCK_NAME.contains(b));
        let separator_at = namespace_at + namespace_length;
        if separator_at >= end {
            return None;
        }
        let name_end = if at_byte(separator_at) == Some(b'/') {
            let name_at = separator_at + 1;
            if name_at >= end {
                return None;
            }
            if !at_byte(name_at).is_some_and(|b| b.is_ascii_lowercase()) {
                at = html_comment_end(text, opening_at, end);
                continue;
            }
            name_at + 1 + span_of(text, name_at + 1, |b| BLOCK_NAME.contains(b))
        } else {
            separator_at
        };
        if name_end >= end {
            return None;
        }
        let after_name_whitespace = span_of(text, name_end, is_block_space);
        let json_at = name_end + after_name_whitespace;
        if json_at >= end {
            return None;
        }
        if after_name_whitespace == 0 {
            at = html_comment_end(text, opening_at, end);
            continue;
        }
        let has_json = at_byte(json_at) == Some(b'{');
        let after_comment_end = html_comment_end(text, opening_at, end);
        if after_comment_end >= end && !text.ends_with(b"-->") && !text.ends_with(b"--!>") {
            return None;
        }
        // Only `-->` closes a delimiter.
        if at_byte(after_comment_end - 2) == Some(b'!') {
            at = after_comment_end;
            continue;
        }
        let closing_at = after_comment_end - 3;
        let void = at_byte(closing_at - 1) == Some(b'/');
        let kind = if void {
            Kind::Void
        } else if has_closer {
            Kind::Closer
        } else {
            Kind::Opener
        };
        let delimiter = |json_length| Delimiter {
            opening_at,
            namespace_at,
            name_end,
            json_at,
            json_length,
            kind,
        };
        let before_flag = closing_at - usize::from(void);
        if !has_json {
            if json_at == before_flag {
                return Some(delimiter(0));
            }
            at = after_comment_end;
            continue;
        }
        // Back from the closer: whitespace, then the JSON's last `}`.
        let mut json_length = 0;
        let mut after_json_whitespace = 0;
        let mut char_at = before_flag;
        while char_at > json_at + 1 {
            char_at -= 1;
            match at_byte(char_at) {
                Some(b) if is_block_space(&b) => after_json_whitespace += 1,
                Some(b'}') => {
                    json_length = char_at - json_at + 1;
                    break;
                }
                _ => break,
            }
        }
        if json_length == 0 || after_json_whitespace == 0 {
            at = after_comment_end;
            continue;
        }
        return Some(delimiter(json_length));
    }
    None
}

#[cfg(test)]
mod tests;
