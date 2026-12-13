// SPDX-License-Identifier: AGPL-3.0-or-later

//! `wp_set_up_cross_origin_isolation()` and
//! `wp_send_document_isolation_policy_header()` (WordPress 7.2,
//! `wp-includes/media.php`): the screens that upload media in the browser
//! answer with `Document-Isolation-Policy: isolate-and-credentialless` to a
//! Chromium 137 or later, which makes the page cross-origin isolated for
//! its `SharedArrayBuffer`. A page that is isolated by mistake breaks the
//! same-origin frames and cross-origin subresources it relies on, so each
//! guard of the PHP function is kept: nothing is sent unless the user may
//! upload files, and not for a screen another editor takes over.

use hyscribe_phpser::{Value, parse_str};

use crate::page::{chromium_version, localhost};

/// The header's name, in the lower case HTTP/2 sends.
pub const HEADER: &str = "document-isolation-policy";

/// The header's value.
pub const VALUE: &str = "isolate-and-credentialless";

/// A screen that may be isolated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// `media-new.php`, Add New Media File (screen `media`).
    MediaNew,
    /// `upload.php`; isolated in grid mode only (`grid`).
    Library {
        /// Whether the library shows its grid.
        grid: bool,
    },
    /// `post.php` and `post-new.php` of a post type the block editor edits.
    Editor,
    /// `site-editor.php`.
    SiteEditor {
        /// `wp_is_block_theme()`.
        block_theme: bool,
    },
}

/// What a request gives to [`sends_header`].
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// `wp_is_client_side_media_processing_enabled()`.
    pub client_side_media: bool,
    /// The `User-Agent` header.
    pub user_agent: &'a [u8],
    /// `current_user_can( 'upload_files' )`.
    pub can_upload: bool,
    /// The query string, `$_GET`.
    pub query: &'a str,
}

/// `wp_is_client_side_media_processing_enabled()` before its filter: a
/// secure site, or a host that is `localhost` or under it.
#[must_use]
pub fn client_side_media(secure_site: bool, origin: &str) -> bool {
    secure_site || localhost(origin)
}

/// `wp_is_document_isolation_policy_supported()`: Chromium 137 or later.
#[must_use]
pub fn supported(user_agent: &[u8]) -> bool {
    chromium_version(user_agent).is_some_and(|version| version >= 137)
}

/// Whether `screen` answers with the header: `wp_set_up_cross_origin_isolation()`
/// then `wp_send_document_isolation_policy_header()`.
#[must_use]
pub fn sends_header(screen: Screen, request: &Request<'_>) -> bool {
    if !request.client_side_media {
        return false;
    }
    let get = parse_str(request.query.as_bytes());
    let media = matches!(
        screen,
        Screen::MediaNew | Screen::Library { grid: true }
    );
    match screen {
        Screen::MediaNew | Screen::Library { grid: true } | Screen::Editor => {}
        Screen::Library { grid: false } => return false,
        // The classic theme's home route shows the site in a frame whose
        // document the editor must reach.
        Screen::SiteEditor { block_theme } => {
            let path = get.get_str("p");
            if !block_theme && path.is_none_or(|path| path == &Value::String(b"/".to_vec())) {
                return false;
            }
        }
    }
    // A page builder that takes over the block editor sets another action.
    if !media
        && get
            .get_str("action")
            .is_some_and(|action| action != &Value::String(b"edit".to_vec()))
    {
        return false;
    }
    request.can_upload && supported(request.user_agent)
}

#[cfg(test)]
mod tests;
