// SPDX-License-Identifier: AGPL-3.0-or-later

//! `wp_feed_namespaces()` of WordPress 7.2: the `xmlns` attributes of a
//! feed's root element, after the `wp_feed_namespaces` filter.

use hyscribe_kses::esc_attr;
use hyscribe_phpser::{Key, Value, is_empty_string};
use icu_properties::CodePointMapData;
use icu_properties::props::GeneralCategory as G;

use crate::outbound::Hooks;

/// A feed's default namespaces: `wp_get_feed_namespaces()`'s `$defaults`.
fn defaults(kind: &str) -> &'static [(&'static str, &'static str)] {
    const CONTENT: (&str, &str) = ("content", "http://purl.org/rss/1.0/modules/content/");
    const DC: (&str, &str) = ("dc", "http://purl.org/dc/elements/1.1/");
    const ATOM: (&str, &str) = ("atom", "http://www.w3.org/2005/Atom");
    const SY: (&str, &str) = ("sy", "http://purl.org/rss/1.0/modules/syndication/");
    match kind {
        "rss2" => &[
            CONTENT,
            ("wfw", "http://wellformedweb.org/CommentAPI/"),
            DC,
            ATOM,
            SY,
            ("slash", "http://purl.org/rss/1.0/modules/slash/"),
        ],
        "rss2-comments" => &[CONTENT, DC, ATOM, SY],
        "rdf" => &[
            ("rdf", "http://www.w3.org/1999/02/22-rdf-syntax-ns#"),
            DC,
            SY,
            ("admin", "http://webns.net/mvcb/"),
            CONTENT,
        ],
        _ => &[("thr", "http://purl.org/syndication/thread/1.0")],
    }
}

/// `/^[\p{L}_][\p{L}\p{M}\p{N}._\-\x{B7}]*\z/u`.
fn valid_prefix(prefix: &[u8]) -> bool {
    let Ok(prefix) = std::str::from_utf8(prefix) else {
        return false;
    };
    let category = |c: char| CodePointMapData::<G>::new().get(c);
    let letter = |c: char| {
        matches!(
            category(c),
            G::UppercaseLetter
                | G::LowercaseLetter
                | G::TitlecaseLetter
                | G::ModifierLetter
                | G::OtherLetter
        )
    };
    let mut chars = prefix.chars();
    chars
        .next()
        .is_some_and(|first| letter(first) || first == '_')
        && chars.all(|c| {
            letter(c)
                || matches!(c, '.' | '_' | '-' | '\u{b7}')
                || matches!(
                    category(c),
                    G::NonspacingMark
                        | G::SpacingMark
                        | G::EnclosingMark
                        | G::DecimalNumber
                        | G::LetterNumber
                        | G::OtherNumber
                )
        })
}

/// `wp_get_feed_namespaces( $type )`: the prefixes and URIs, in the order
/// the filter left them, with the defaults put back over what it changed.
fn get(hooks: &dyn Hooks, kind: &str) -> Vec<(Vec<u8>, Vec<u8>)> {
    let defaults = defaults(kind);
    let given = Value::Array(
        defaults
            .iter()
            .map(|(prefix, uri)| {
                (
                    Key::String(prefix.as_bytes().to_vec()),
                    Value::String(uri.as_bytes().to_vec()),
                )
            })
            .collect(),
    );
    // An answer that is not an array is an empty one to PHP, and the
    // `array_merge()` brings the defaults back; an integer key is renumbered
    // and no valid prefix.
    let Value::Array(filtered) = hooks.wp_feed_namespaces(given, kind) else {
        return defaults_only(defaults);
    };
    let mut merged: Vec<(Vec<u8>, Value)> = filtered
        .into_iter()
        .filter_map(|(key, value)| match key {
            Key::String(prefix) => Some((prefix, value)),
            Key::Int(_) => None,
        })
        .collect();
    for (prefix, uri) in defaults {
        let uri = Value::String(uri.as_bytes().to_vec());
        match merged
            .iter_mut()
            .find(|(known, _)| known == prefix.as_bytes())
        {
            Some(entry) => entry.1 = uri,
            None => merged.push((prefix.as_bytes().to_vec(), uri)),
        }
    }
    merged
        .into_iter()
        .filter(|(prefix, _)| {
            valid_prefix(prefix)
                && !["xml", "xmlns"]
                    .iter()
                    .any(|reserved| prefix.eq_ignore_ascii_case(reserved.as_bytes()))
        })
        .filter_map(|(prefix, uri)| match uri {
            Value::String(uri) if !is_empty_string(&uri) => Some((prefix, uri)),
            _ => None,
        })
        .collect()
}

fn defaults_only(defaults: &[(&str, &str)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    defaults
        .iter()
        .map(|(prefix, uri)| (prefix.as_bytes().to_vec(), uri.as_bytes().to_vec()))
        .collect()
}

/// `wp_feed_namespaces( $type )`: each namespace as `xmlns:prefix="uri"`
/// and the template's line break and tab after it.
pub(super) fn print(hooks: &dyn Hooks, kind: &str) -> Vec<u8> {
    get(hooks, kind)
        .into_iter()
        .flat_map(|(prefix, uri)| {
            let uri = esc_attr(&uri);
            [
                b"xmlns:".as_slice(),
                &prefix,
                b"=\"",
                uri.as_bytes(),
                b"\"\n\t",
            ]
            .concat()
        })
        .collect()
}

#[cfg(test)]
mod tests;
