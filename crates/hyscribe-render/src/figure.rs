// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `<figure ... class>...</figure>` patterns two blocks match with a
//! regular expression, `/<figure\s+[^>]*\bwp-block-embed\b[^>]*>.*?<\/figure>/is`
//! of the cover and `/<figure[^>]*\bwp-block-image\b[^>]*>.*?<\/figure>/s` of
//! the gallery, found in time linear in the text: an opening tag ends at the
//! first `>`, the class has to be inside it, and a tag that has none or no
//! closing tag after it rules out every opener inside or after it.

use std::ops::RangeInclusive;

use crate::blocks::is_pcre_space;
use crate::formatting::{find, is_word};

/// The matches of one of the patterns, in order, as the start and end of
/// each in the text.
pub(crate) struct Figures<'a> {
    text: Vec<u8>,
    class: &'a [u8],
    /// Whether the pattern is `<figure\s+` and ignores case.
    spaced: bool,
    from: usize,
    /// The span of an opening tag with no such class: an opener inside it has
    /// the same end and a part of it, so it has none either.
    ruled_out: RangeInclusive<usize>,
}

impl<'a> Figures<'a> {
    /// The matches of the pattern for `class`: with `spaced`, the cover's,
    /// which needs white space after `<figure` and ignores case.
    pub(crate) fn new(content: &[u8], class: &'a [u8], spaced: bool) -> Figures<'a> {
        Figures {
            text: if spaced {
                content.to_ascii_lowercase()
            } else {
                content.to_vec()
            },
            class,
            spaced,
            from: 0,
            ruled_out: 0..=0,
        }
    }

    /// Whether `class` stands in `tag` (which starts at `at` in the text)
    /// with a word boundary at both ends.
    fn has_class(&self, at: usize, end: usize) -> bool {
        let tag = self.text.get(at..end).unwrap_or_default();
        let mut next = 0;
        while let Some(found) = find(tag, next, self.class) {
            let before = self.text.get(at + found - 1).copied();
            let after = self.text.get(at + found + self.class.len()).copied();
            if !before.is_some_and(is_word) && !after.is_some_and(is_word) {
                return true;
            }
            next = found + 1;
        }
        false
    }
}

impl Iterator for Figures<'_> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<(usize, usize)> {
        const OPEN: &[u8] = b"<figure";
        const CLOSE: &[u8] = b"</figure>";
        while let Some(start) = find(&self.text, self.from, OPEN) {
            self.from = start + 1;
            let after = start + OPEN.len();
            let spaced = !self.spaced || self.text.get(after).copied().is_some_and(is_pcre_space);
            if !spaced || self.ruled_out.contains(&after) {
                continue;
            }
            // With no `>` left, no later opener has one either.
            let rest = self.text.get(after..).unwrap_or_default();
            let end = after + rest.iter().position(|b| *b == b'>')?;
            if !self.has_class(after, end) {
                self.ruled_out = after..=end;
                continue;
            }
            // Without a closing tag after this one's end there is none after
            // any later opener's either.
            let close = find(&self.text, end, CLOSE)? + CLOSE.len();
            self.from = close;
            return Some((start, close));
        }
        None
    }
}

#[cfg(test)]
mod tests;
