// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn hex_is_lower_case_and_padded() {
    assert_eq!(hex(&[0, 1, 0xab, 0xff]), "0001abff");
    assert_eq!(hex(&[]), "");
}

#[test]
fn encoding_keeps_the_unreserved_and_the_slash_when_asked() {
    let text = "a b/c$d~e-f.g_h+é";
    assert_eq!(encode(text, true), "a%20b/c%24d~e-f.g_h%2B%C3%A9");
    assert_eq!(encode(text, false), "a%20b%2Fc%24d~e-f.g_h%2B%C3%A9");
    assert_eq!(encode("", true), "");
}

#[test]
fn dates_are_those_of_the_calendar() {
    assert_eq!(amz_date(0), "19700101T000000Z");
    assert_eq!(amz_date(1_369_353_600), "20130524T000000Z");
    assert_eq!(amz_date(1_440_938_160), "20150830T123600Z");
    // A leap day, the end of a year and a date before 1970.
    assert_eq!(amz_date(1_709_210_096), "20240229T123456Z");
    assert_eq!(amz_date(1_767_225_599), "20251231T235959Z");
    assert_eq!(amz_date(-1), "19691231T235959Z");
    assert_eq!(amz_date(-86_400 * 365), "19690101T000000Z");
}
