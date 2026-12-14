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
