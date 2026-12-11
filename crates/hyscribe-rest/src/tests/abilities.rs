// SPDX-License-Identifier: AGPL-3.0-or-later

//! `the Abilities API (`/wp-abilities/v1`)` answered as PHP 7.2
//! answers them for a visitor and each role, over the default install.

#[test]
fn abilities_answer_as_php() {
    let goldens = [(
        super::content::default_install(),
        include_str!("../../tests/golden/abilities.tsv"),
        false,
    )];
    let (failures, not_served) = super::mismatches(&goldens, true, &|case| {
        // PHP's answers a visitor and the wrong methods get never reach
        // the abilities that need the PHP environment or the content
        // query, or a list of user names.
        case.status == 200
            && case.method == "GET"
            && (case.target.contains("get-environment-info/run")
                || case.target.contains("content-query/run")
                || case.target.contains("input[where][usernames]"))
    });
    assert!(
        failures.is_empty(),
        "{} failures\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(not_served, 16);
}
