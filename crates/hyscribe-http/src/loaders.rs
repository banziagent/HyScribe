// SPDX-License-Identifier: AGPL-3.0-or-later

//! The admin's former concatenating loaders, `load-styles.php` and
//! `load-scripts.php`, at `/hs-admin/load-styles` and `/hs-admin/load-scripts`.
//! WordPress 7.2 no longer concatenates: each file answers 410 with a plain
//! text line, whatever the query, method or conditional headers, and loads
//! nothing.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Which loader a path is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Loader {
    Styles,
    Scripts,
}

impl Loader {
    /// The loader at `path`, if any.
    pub(crate) fn at(path: &str) -> Option<Loader> {
        match path {
            "/hs-admin/load-styles" => Some(Loader::Styles),
            "/hs-admin/load-scripts" => Some(Loader::Scripts),
            _ => None,
        }
    }
}

/// The loader's response: 410 Gone and what it says.
pub(crate) fn gone(loader: Loader) -> Response {
    let body = match loader {
        Loader::Styles => "Styles are no longer concatenated.",
        Loader::Scripts => "Scripts are no longer concatenated.",
    };
    let mut response = (StatusCode::GONE, body).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=UTF-8"),
    );
    response
}
