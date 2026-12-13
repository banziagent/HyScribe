// SPDX-License-Identifier: AGPL-3.0-or-later

use hyscribe_phpser::unserialize;
use hyscribe_testkit::hooks::recorded;
use hyscribe_testkit::unhex;

use super::*;

/// What PHP printed for each feed type and answer of `wp_feed_namespaces`
/// (`reference/feed/namespaces-golden.php`), the answers given back as PHP
/// gave them.
#[test]
fn the_namespaces_are_php_s() {
    let golden = include_str!("../../../tests/golden/feed-namespaces.tsv");
    let mut filtered = 0;
    for line in golden.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let expected = unhex(f[2]);
        let printed = if f[1] == "-" {
            print(&(), f[0])
        } else {
            let answer = unserialize(&unhex(f[1])).unwrap();
            let answers = [("wp_feed_namespaces", answer)];
            let (printed, fired) = recorded(&answers, || print(&(), f[0]));
            assert_eq!(fired.len(), 1, "{line}");
            filtered += 1;
            printed
        };
        assert_eq!(
            String::from_utf8_lossy(&printed),
            String::from_utf8_lossy(&expected),
            "{line}"
        );
    }
    assert_eq!((golden.lines().count(), filtered), (75, 70));
}

/// The filter gets the feed's defaults, keyed by prefix, and its type.
#[test]
fn the_filter_gets_the_defaults_and_the_type() {
    let (_, fired) = recorded(&[], || print(&(), "rss2-comments"));
    let prefixes = ["content", "dc", "atom", "sy"];
    let defaults = Value::Array(
        prefixes
            .iter()
            .zip(defaults("rss2-comments"))
            .map(|(prefix, (_, uri))| {
                (
                    Key::String(prefix.as_bytes().to_vec()),
                    Value::String(uri.as_bytes().to_vec()),
                )
            })
            .collect(),
    );
    let kind = Value::String(b"rss2-comments".to_vec());
    assert_eq!(
        fired,
        [("wp_feed_namespaces".to_string(), defaults, vec![kind])]
    );
}
