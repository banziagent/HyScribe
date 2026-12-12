// SPDX-License-Identifier: AGPL-3.0-or-later

//! XML sitemaps as `WP_Sitemaps_Renderer` prints them. WordPress 7.2 prints
//! no XSL stylesheet with them and answers no stylesheet request.

use hyscribe_kses::esc_url;

/// A `<url>` of a sitemap.
pub struct Entry {
    /// `loc`.
    pub loc: Vec<u8>,
    /// `lastmod`, a `DATE_W3C` date.
    pub lastmod: Option<String>,
}

/// The sitemap index listing `locs`.
pub fn index(locs: &[Vec<u8>]) -> Vec<u8> {
    let mut xml = document(b"sitemapindex");
    for loc in locs {
        xml.extend_from_slice(b"<sitemap><loc>");
        xml.extend(text(&esc_url(loc)));
        xml.extend_from_slice(b"</loc></sitemap>");
    }
    xml.extend_from_slice(b"</sitemapindex>\n");
    xml
}

/// The sitemap of `entries`.
pub fn urlset(entries: &[Entry]) -> Vec<u8> {
    let mut xml = document(b"urlset");
    for entry in entries {
        xml.extend_from_slice(b"<url><loc>");
        xml.extend(text(&esc_url(&entry.loc)));
        xml.extend_from_slice(b"</loc>");
        if let Some(lastmod) = &entry.lastmod {
            xml.extend_from_slice(b"<lastmod>");
            xml.extend(text(lastmod.as_bytes()));
            xml.extend_from_slice(b"</lastmod>");
        }
        xml.extend_from_slice(b"</url>");
    }
    xml.extend_from_slice(b"</urlset>\n");
    xml
}

/// The declaration and the open root element, as
/// `SimpleXMLElement::asXML()` prints them.
fn document(root: &[u8]) -> Vec<u8> {
    [
        &b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<"[..],
        root,
        b" xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    ]
    .concat()
}

/// `addChild()`'s text: entity references read, then escaped for XML.
fn text(value: &[u8]) -> Vec<u8> {
    let value = String::from_utf8_lossy(value)
        .replace("&#038;", "&")
        .replace("&#039;", "'");
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .into_bytes()
}

#[cfg(test)]
mod tests;
