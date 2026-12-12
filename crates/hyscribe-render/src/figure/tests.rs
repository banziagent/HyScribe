// SPDX-License-Identifier: AGPL-3.0-or-later

use super::Figures;

fn spans(text: &str, class: &str, spaced: bool) -> Vec<(usize, usize)> {
    Figures::new(text.as_bytes(), class.as_bytes(), spaced).collect()
}

#[test]
fn the_gallery_pattern_needs_no_space_and_keeps_case() {
    let image = |text: &str| spans(text, "wp-block-image", false);
    assert_eq!(
        image("<figure class=\"wp-block-image\">a</figure>"),
        [(0, 41)]
    );
    // `<figure[^>]*` takes any tag name starting with `figure`.
    assert_eq!(
        image("<figures class=\"wp-block-image\">a</figure>"),
        [(0, 42)]
    );
    assert_eq!(image("<FIGURE class=\"wp-block-image\">a</FIGURE>"), []);
    assert_eq!(image("<figure class=\"WP-BLOCK-IMAGE\">a</figure>"), []);
    // The class needs a word boundary on both sides, and a hyphen is one.
    assert_eq!(image("<figurewp-block-image>a</figure>"), []);
    assert_eq!(image("<figure class=\"wp-block-images\">a</figure>"), []);
    assert_eq!(image("<figure class=\"xwp-block-image\">a</figure>"), []);
    assert_eq!(
        image("<figure class=\"wp-block-image-x\">a</figure>"),
        [(0, 43)]
    );
    assert_eq!(
        image("<figure class=\"wp-block-images wp-block-image\">a</figure>"),
        [(0, 57)]
    );
    // The class is in the opening tag, which ends at the first `>`.
    assert_eq!(image("<figure x>wp-block-image</figure>"), []);
    assert_eq!(image("<figure class=\"wp-block-image\" a</figure>"), []);
}

#[test]
fn matches_do_not_overlap_and_each_ends_at_the_first_close() {
    let image = |text: &str| spans(text, "wp-block-image", false);
    let one = "<figure class=\"wp-block-image\">a</figure>";
    let text = format!("<figure>x</figure>{one}<p>{one}<figure class=\"wp-block-image\">open");
    assert_eq!(image(&text), [(18, 59), (62, 103)]);
    // A nested figure ends the match at the first closing tag.
    let nested =
        "<figure class=\"wp-block-image\"><figure class=\"wp-block-image\">a</figure>b</figure>";
    assert_eq!(image(nested), [(0, 72)]);
}

#[test]
fn the_cover_pattern_needs_space_and_ignores_case() {
    let embed = |text: &str| spans(text, "wp-block-embed", true);
    assert_eq!(
        embed("<figure class=\"wp-block-embed\">a</figure>b"),
        [(0, 41)]
    );
    assert_eq!(embed("<FIGURE\tCLASS=wp-block-embed>y</FIGURE>"), [(0, 39)]);
    assert_eq!(embed("<figure/class=\"wp-block-embed\">a</figure>"), []);
    assert_eq!(embed("<figure>a</figure>"), []);
    assert_eq!(embed("<figure x>wp-block-embed</figure>"), []);
    assert_eq!(embed("<figure class=\"wp-block-embed\">no close"), []);
}

/// Each scan runs in a time that does not grow with the square of the text.
#[test]
fn the_scan_is_linear() {
    const MIB: usize = 1 << 20;
    let bounded = |text: String, class: &str, spaced: bool| {
        let started = std::time::Instant::now();
        let found = spans(&text, class, spaced);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "{:?} for {} bytes",
            started.elapsed(),
            text.len()
        );
        found
    };
    let repeat =
        |unit: &str, tail: &str| [unit.repeat(MIB / unit.len()), tail.to_string()].concat();
    for (class, spaced) in [("wp-block-embed", true), ("wp-block-embed", false)] {
        // Unclosed figures, and tags that never end.
        let unit = "<figure class=\"wp-block-embed\">";
        assert_eq!(bounded(repeat(unit, ""), class, spaced), []);
        assert_eq!(
            bounded(
                repeat("<figure class=\"wp-block-embed\" ", ""),
                class,
                spaced
            ),
            []
        );
        // Many openers with no class in one tag, then a tag with one.
        assert_eq!(
            bounded(repeat("<figure x ", ">wp-block-embed"), class, spaced),
            []
        );
        let tail = "<figure class=\"wp-block-embed\">a</figure>";
        let found = bounded(repeat("<figure x ", &format!(">{tail}")), class, spaced);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, MIB - MIB % 10 + 1);
    }
    // A first opener that is no figure tag, then many that carry no class.
    let text = format!(
        "<FIGURE/class=\"wp-block-embed\">{}",
        "<figure x>".repeat(MIB / 10)
    );
    assert_eq!(bounded(text, "wp-block-embed", true), []);
    // Many closed figures are all found.
    let unit = "<figure class=\"wp-block-image\">a</figure>";
    assert_eq!(
        bounded(repeat(unit, ""), "wp-block-image", false).len(),
        MIB / unit.len()
    );
}
