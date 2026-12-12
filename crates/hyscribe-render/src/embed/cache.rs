// SPDX-License-Identifier: AGPL-3.0-or-later

//! The embeds a block fetches with no post to keep them in: `WP_Embed`
//! caches an embed in the post's meta, which a block outside content has no
//! post for, and ADR 0003 forbids a row PHP would not write, so the site
//! keeps them in memory for a while. Each entry is the embed's HTML or that
//! it failed; the cache holds a bounded number and drops the oldest.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use hyscribe_phpser::md5;

/// How long an embed, or a failure to fetch one, is kept.
const TTL: Duration = Duration::from_secs(3600);

/// The most embeds kept.
const CAPACITY: usize = 256;

/// What an embed fetch gave: the HTML, or `None` when it failed.
type Entry = (Instant, Option<Vec<u8>>);

/// The embeds fetched lately, by `md5( $url . $size )` of the site.
#[derive(Debug, Default)]
pub struct OembedCache {
    entries: Mutex<HashMap<String, Entry>>,
}

impl OembedCache {
    /// The key of an embed: WP_Embed's md5 of the URL and what it was asked.
    pub(crate) fn key(home: &[u8], url: &[u8], width: i64, height: i64) -> String {
        md5(&[home, b"\0", url, format!("\0{width}x{height}").as_bytes()].concat())
    }

    /// The entries; a panic while they were held leaves them as they were.
    fn entries(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What `key` holds at `now`: the HTML or its failure, `None` for an
    /// embed that was not fetched lately.
    pub(crate) fn get(&self, key: &str, now: Instant) -> Option<Option<Vec<u8>>> {
        let entries = self.entries();
        let (at, html) = entries.get(key)?;
        (now.saturating_duration_since(*at) < TTL).then(|| html.clone())
    }

    /// Keeps `html` under `key` from `now`, making room first.
    pub(crate) fn put(&self, key: String, html: Option<Vec<u8>>, now: Instant) {
        let mut entries = self.entries();
        if entries.len() >= CAPACITY && !entries.contains_key(&key) {
            entries.retain(|_, (at, _)| now.saturating_duration_since(*at) < TTL);
        }
        if entries.len() >= CAPACITY && !entries.contains_key(&key) {
            let oldest: Vec<String> = entries
                .iter()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(key, _)| key.clone())
                .into_iter()
                .collect();
            // One: a full cache has an oldest.
            for oldest in oldest {
                entries.remove(&oldest);
            }
        }
        entries.insert(key, (now, html));
    }

    /// How many embeds are kept.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries().len()
    }
}

#[cfg(test)]
mod tests;
