// SPDX-License-Identifier: AGPL-3.0-or-later

//! `/wp-content/uploads/...` from the uploads folder, as Apache serves a
//! site's uploads: the file's bytes, never run, with `Last-Modified` and an
//! `ETag` from its size and time, and conditional requests answered. Uploads
//! kept in a bucket are sent to the public URL, or streamed from the bucket
//! in ranges of the object, never held whole (ADR 0029). A
//! path that is not a plain file inside the folder (`..`, a hidden name, a
//! link leading out) is not found. Images, audio, video, PDFs and plain
//! text are shown in the browser with their type; any other file, HTML and
//! SVG among them, is sent as a download, so nothing uploaded runs as the
//! site's own page.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse as _, Response};
use hyper::body::{Frame, SizeHint};
use hyscribe_image::upload::wp_check_filetype;
use hyscribe_phpser::urldecode;

use super::Place;
use super::range::{Range, parse};
use super::remote::Remote;
use super::store::Local;
use crate::Site;

/// The URL path the uploads folder is served at.
const PREFIX: &str = "/wp-content/uploads/";

/// The type a file is shown with, `None` for one only downloaded.
fn shown(name: &str) -> Option<&'static str> {
    let (_, kind) = wp_check_filetype(name, false)?;
    let shown = ["image/", "audio/", "video/"]
        .iter()
        .any(|group| kind.starts_with(group))
        && kind != "image/svg+xml";
    (shown || kind == "application/pdf" || kind == "text/plain").then_some(kind)
}

/// How many requests read from a bucket at once: the others are told to
/// come back, so a burst of downloads cannot take every connection.
const READERS: usize = 32;

/// The bytes read from the bucket for one chunk of a body.
const CHUNK: u64 = 4 << 20;

static READS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(READERS);

/// The upload at the URL path `path`, answering `headers`' preconditions
/// at `now`; `None` for a path outside the uploads or a file not there.
pub(crate) async fn serve(
    site: &Site,
    path: &str,
    headers: &HeaderMap,
    now: u64,
) -> Option<Response> {
    let uploads = site.uploads.as_ref()?;
    let relative = path.strip_prefix(PREFIX)?;
    // Apache decodes the path, a `+` staying a `+`.
    let decoded = urldecode(relative.replace('+', "%2B").as_bytes());
    let decoded = String::from_utf8(decoded).ok()?;
    if !decoded.split('/').all(super::stays) {
        return None;
    }
    match uploads.place() {
        Place::Folder(local) => folder(local, &decoded, headers, now),
        Place::Bucket(remote) => bucket(remote, &decoded, headers, now).await,
    }
}

/// `Content-Disposition: attachment` for a file the browser must not show.
fn download(response: &mut Response, kind: Option<&str>) {
    if kind.is_none() {
        let download = HeaderValue::from_static("attachment");
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, download);
    }
}

/// `decoded` from the uploads folder.
fn folder(local: &Local, decoded: &str, headers: &HeaderMap, now: u64) -> Option<Response> {
    let object = local.object(decoded)?;
    let modified = object.modified;
    let etag = format!("\"{:x}-{:x}\"", object.bytes.len(), modified);
    let name = decoded.rsplit('/').next().unwrap_or_default();
    let kind = shown(name);
    let response = (kind.unwrap_or("application/octet-stream"), object.bytes);
    let mut response = crate::files::conditional(headers, response, (Some(modified), etag), now);
    download(&mut response, kind);
    Some(response)
}

/// `decoded` from the bucket: moved to the public URL when there is one,
/// else streamed.
async fn bucket(
    remote: &Arc<Remote>,
    decoded: &str,
    headers: &HeaderMap,
    now: u64,
) -> Option<Response> {
    if let Some(public) = remote.public() {
        let encoded = hyscribe_phpser::rawurlencode(decoded.as_bytes());
        let encoded = String::from_utf8_lossy(&encoded).replace("%2F", "/");
        let location = HeaderValue::try_from(format!("{public}/{encoded}")).ok()?;
        let moved = (
            StatusCode::MOVED_PERMANENTLY,
            [(header::LOCATION, location)],
        );
        return Some(moved.into_response());
    }
    let Ok(permit) = READS.try_acquire() else {
        let busy = [(header::RETRY_AFTER, HeaderValue::from_static("1"))];
        return Some((StatusCode::SERVICE_UNAVAILABLE, busy).into_response());
    };
    let (reader, file) = (Arc::clone(remote), decoded.to_string());
    let meta = tokio::task::spawn_blocking(move || reader.stat(&file))
        .await
        .ok()??;
    let etag = meta.etag.clone().unwrap_or_else(|| {
        format!(
            "\"{:x}-{:x}\"",
            meta.size,
            meta.modified.unwrap_or_default()
        )
    });
    let name = decoded.rsplit('/').next().unwrap_or_default();
    let kind = shown(name);
    let kind_header = kind.unwrap_or("application/octet-stream");
    let mut response = crate::files::conditional(
        headers,
        (kind_header, ""),
        (meta.modified, etag.clone()),
        now,
    );
    download(&mut response, kind);
    let accept = HeaderValue::from_static("bytes");
    response.headers_mut().insert(header::ACCEPT_RANGES, accept);
    if response.status() != StatusCode::OK {
        return Some(response);
    }
    // `If-Range` asks for the part only when it names this object's tag.
    let value = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let whole = value(header::IF_RANGE).is_some_and(|tag| tag != etag);
    let asked = value(header::RANGE).filter(|_| !whole);
    let (first, last) = match parse(asked, meta.size) {
        Range::Whole => (0, meta.size.saturating_sub(1)),
        Range::Part(first, last) => {
            *response.status_mut() = StatusCode::PARTIAL_CONTENT;
            let part = format!("bytes {first}-{last}/{}", meta.size);
            response
                .headers_mut()
                .insert(header::CONTENT_RANGE, HeaderValue::try_from(part).ok()?);
            (first, last)
        }
        Range::Unsatisfiable => {
            *response.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
            let all = HeaderValue::try_from(format!("bytes */{}", meta.size)).ok()?;
            response.headers_mut().insert(header::CONTENT_RANGE, all);
            return Some(response);
        }
    };
    let length = if meta.size == 0 { 0 } else { last - first + 1 };
    response
        .headers_mut()
        .insert(header::CONTENT_LENGTH, HeaderValue::from(length));
    if length > 0 {
        let stream = Streamed {
            remote: Arc::clone(remote),
            file: decoded.to_string(),
            next: first,
            last,
            left: length,
            pending: None,
            _permit: permit,
        };
        *response.body_mut() = Body::new(stream);
    }
    Some(response)
}

/// A range of an object sent in chunks, each read from the bucket as the
/// client takes the one before, so what is held is one chunk, not the file.
struct Streamed {
    remote: Arc<Remote>,
    file: String,
    next: u64,
    last: u64,
    left: u64,
    pending: Option<tokio::task::JoinHandle<Option<Vec<u8>>>>,
    _permit: tokio::sync::SemaphorePermit<'static>,
}

impl hyper::body::Body for Streamed {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        let this = self.get_mut();
        if this.pending.is_none() {
            if this.next > this.last {
                return Poll::Ready(None);
            }
            let first = this.next;
            let end = first.saturating_add(CHUNK - 1).min(this.last);
            this.next = end + 1;
            let (remote, file) = (Arc::clone(&this.remote), this.file.clone());
            this.pending = Some(tokio::task::spawn_blocking(move || {
                remote.range(&file, (first, end))
            }));
        }
        let Some(pending) = this.pending.as_mut() else {
            return Poll::Ready(None);
        };
        let Poll::Ready(read) = std::future::Future::poll(Pin::new(pending), cx) else {
            return Poll::Pending;
        };
        this.pending = None;
        Poll::Ready(Some(match read {
            Ok(Some(bytes)) => {
                this.left = this.left.saturating_sub(bytes.len() as u64);
                Ok(Frame::data(Bytes::from(bytes)))
            }
            _ => Err(std::io::Error::other(
                "an upload could not be read from the bucket",
            )),
        }))
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(self.left)
    }
}

#[cfg(test)]
mod tests;
