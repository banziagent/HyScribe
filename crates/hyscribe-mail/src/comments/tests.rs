// SPDX-License-Identifier: AGPL-3.0-or-later

use super::isolate;

#[test]
fn line_breaks_become_one_space_and_the_ends_are_trimmed() {
    assert_eq!(isolate(b"plain"), b"plain");
    assert_eq!(isolate(b"a\r\nb"), b"a b");
    assert_eq!(isolate(b"a\n\n\r\rb"), b"a b");
    assert_eq!(isolate(b"a\nb\rc"), b"a b c");
    assert_eq!(isolate(b"\r\n a \r\n"), b"a");
    assert_eq!(isolate(b" \t\0\x0b a b \x0b\0\t "), b"a b");
    assert_eq!(isolate(b" \r\n "), b"");
    assert_eq!(isolate(b""), b"");
}
