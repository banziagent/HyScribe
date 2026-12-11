// SPDX-License-Identifier: AGPL-3.0-or-later

//! The block parser accepts any bytes, and the HTML it splits out never
//! exceeds the input.

#![no_main]

use libfuzzer_sys::fuzz_target;

fn html_len(blocks: &[hyscribe_render::blocks::Block]) -> usize {
    blocks
        .iter()
        .map(|b| b.inner_html.len() + html_len(&b.inner_blocks))
        .sum()
}

fuzz_target!(|data: &[u8]| {
    let blocks = hyscribe_render::blocks::parse_blocks(data);
    // Each byte of HTML lands in one block, as 7.2's parser nests the blocks
    // a document ends inside instead of copying the tail into each.
    assert!(html_len(&blocks) <= data.len());
});
