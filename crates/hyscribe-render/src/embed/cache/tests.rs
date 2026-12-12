// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use super::{CAPACITY, OembedCache, TTL};

#[test]
fn keys_differ_by_site_url_and_size() {
    let key = OembedCache::key(b"h", b"u", 500, 750);
    assert_eq!(key.len(), 32);
    assert_eq!(key, OembedCache::key(b"h", b"u", 500, 750));
    for other in [
        OembedCache::key(b"i", b"u", 500, 750),
        OembedCache::key(b"h", b"v", 500, 750),
        OembedCache::key(b"h", b"u", 501, 750),
        OembedCache::key(b"h", b"u", 500, 751),
        OembedCache::key(b"hu", b"", 500, 750),
    ] {
        assert_ne!(key, other);
    }
}

#[test]
fn an_embed_and_a_failure_are_kept_until_the_ttl() {
    let cache = OembedCache::default();
    let start = Instant::now();
    assert_eq!(cache.get("a", start), None);
    cache.put("a".into(), Some(b"<iframe>".to_vec()), start);
    cache.put("b".into(), None, start);
    let almost = start + TTL - Duration::from_secs(1);
    assert_eq!(cache.get("a", almost), Some(Some(b"<iframe>".to_vec())));
    assert_eq!(cache.get("b", almost), Some(None));
    assert_eq!(cache.get("a", start + TTL), None);
    // A time before the entry's own counts as no time passed.
    assert_eq!(cache.get("b", start), Some(None));
}

#[test]
fn a_full_cache_drops_what_expired_and_then_the_oldest() {
    let cache = OembedCache::default();
    let start = Instant::now();
    for n in 0..CAPACITY {
        let at = start + Duration::from_millis(u64::try_from(n).unwrap());
        cache.put(format!("k{n}"), None, at);
    }
    assert_eq!(cache.len(), CAPACITY);
    // An entry already kept is replaced in place.
    cache.put(
        "k5".into(),
        Some(b"x".to_vec()),
        start + Duration::from_secs(1),
    );
    assert_eq!(cache.len(), CAPACITY);
    assert_eq!(cache.get("k0", start), Some(None));
    // Nothing expired: the oldest goes.
    let later = start + Duration::from_secs(3000);
    cache.put("new".into(), None, later);
    assert_eq!(cache.len(), CAPACITY);
    assert_eq!(cache.get("k0", start), None);
    assert!(cache.get("k1", start).is_some());
    assert!(cache.get("new", start).is_some());
    // Everything but the newest expired: they all go.
    let last = start + Duration::from_secs(3700);
    cache.put("late".into(), None, last);
    // The ones kept from before the ttl are gone, "new" is not.
    assert_eq!(cache.len(), 2);
    assert!(cache.get("new", last).is_some());
    assert!(cache.get("k1", start).is_none());
}

#[test]
fn a_cache_with_room_keeps_what_expired() {
    let cache = OembedCache::default();
    let start = Instant::now();
    cache.put("a".into(), None, start);
    cache.put("b".into(), None, start + TTL + Duration::from_secs(1));
    assert_eq!(cache.len(), 2);
}

#[test]
fn an_entry_as_old_as_the_ttl_has_expired() {
    let cache = OembedCache::default();
    let start = Instant::now();
    for n in 0..CAPACITY {
        cache.put(format!("k{n}"), None, start);
    }
    cache.put("new".into(), None, start + TTL);
    assert_eq!(cache.len(), 1);
}

#[test]
fn a_panic_while_the_cache_was_held_leaves_it_usable() {
    let cache = std::sync::Arc::new(OembedCache::default());
    let start = Instant::now();
    cache.put("a".into(), None, start);
    let held = std::sync::Arc::clone(&cache);
    let panicked = std::thread::spawn(move || {
        let _guard = held.entries();
        panic!("while held");
    })
    .join();
    assert!(panicked.is_err());
    assert_eq!(cache.get("a", start), Some(None));
    cache.put("b".into(), None, start);
    assert_eq!(cache.len(), 2);
}
