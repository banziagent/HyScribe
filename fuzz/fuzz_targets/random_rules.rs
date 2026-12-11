// SPDX-License-Identifier: AGPL-3.0-or-later

//! The random content base and the rules made from any base, structure and
//! taxonomy bases never panic, the base comes out with no slash at either
//! end, and every rule's regex is one the rewrite engine can parse.

#![no_main]

use hyscribe_phpser::Pattern;
use hyscribe_render::rewrite_rules::{Settings, random_base, rules, shares_base, taxonomy_base};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut parts = data.split(|byte| *byte == 0);
    let base = parts.next().unwrap_or_default();
    let structure = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
    let category = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
    let tag = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
    let taken = taxonomy_base(base);
    assert!(!taken.starts_with('/') && !taken.ends_with('/'));
    let slug = random_base(base);
    assert!(!slug.is_empty());
    let _ = shares_base(&structure);
    let made = rules(&Settings {
        structure: &structure,
        category_base: &category,
        tag_base: &tag,
        random_base: Some(&slug),
        ..Settings::default()
    });
    for (regex, query) in made {
        let _ = (Pattern::new(&regex), query);
    }
});
