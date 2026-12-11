// SPDX-License-Identifier: AGPL-3.0-or-later

//! `/wp/v2/entity-actions` and `/wp/v2/entity-fields` answered as PHP 7.2
//! answers them for a visitor and each role, over the default install.

#[test]
fn entities_answer_as_php() {
    let goldens = [(
        super::content::default_install(),
        include_str!("../../tests/golden/entities.tsv"),
        false,
    )];
    let (failures, not_served) = super::mismatches(&goldens, true, &|_| false);
    assert!(
        failures.is_empty(),
        "{} failures\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(not_served, 0);
}
