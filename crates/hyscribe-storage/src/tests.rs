// SPDX-License-Identifier: AGPL-3.0-or-later

#[test]
fn the_fuzz_entry_point_reads_every_shape() {
    for data in [
        &b"<a><b>t</b></a>"[..],
        b"<ListBucketResult><Contents><Key>a</Key><Size>1</Size></Contents></ListBucketResult>",
        b"<Error><Code>X</Code></Error>",
        b"<a>",
        b"<!DOCTYPE a>",
        b"",
        b"\xff",
    ] {
        crate::fuzzing::xml(data);
    }
}

#[test]
fn the_credentials_entry_point_reads_every_shape() {
    for data in [
        &br#"{"AccessKeyId":"A","SecretAccessKey":"S","Expiration":"2026-12-14T13:00:00Z"}"#[..],
        br#"{"access_token":"t","expires_on":"1"}"#,
        b"Zm9vYg==",
        b"2026-12-14T07:30:00Z",
        b"",
        b"\xff\x00",
    ] {
        crate::fuzzing::credentials(data);
    }
}
