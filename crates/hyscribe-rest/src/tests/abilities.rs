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
        // the ability that reads the PHP environment.
        case.status == 200
            && case.method == "GET"
            && case.target.contains("get-environment-info/run")
    });
    assert!(
        failures.is_empty(),
        "{} failures\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(not_served, 1);
}

/// Ipsum's ability is registered while Ipsum is the active theme: listed,
/// filtered and read as PHP does, and refused (501) where PHP runs it.
#[test]
fn a_theme_s_ability_answers_as_php() {
    static CONTENT: std::sync::OnceLock<super::Content> = std::sync::OnceLock::new();
    let content = CONTENT.get_or_init(|| {
        super::content::default_install_with(include_str!(
            "../../../../reference/rest/abilities-ipsum.sql"
        ))
    });
    let golden = include_str!("../../tests/golden/abilities-ipsum.tsv");
    let guide_runs = |case: &super::RestCase| case.status == 200 && case.target.contains("/run");
    let (failures, not_served) = super::mismatches(&[(content, golden, false)], true, &guide_runs);
    assert!(
        failures.is_empty(),
        "{} failures\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(not_served, 1);
}

/// The content query over posts and pages of every status, by each role,
/// in the time zone of Kolkata, as PHP answers it.
#[test]
fn content_queries_answer_as_php() {
    static CONTENT: std::sync::OnceLock<super::Content> = std::sync::OnceLock::new();
    let content = CONTENT.get_or_init(|| {
        super::content::default_install_with(include_str!(
            "../../../../reference/rest/abilities-content.sql"
        ))
    });
    let golden = include_str!("../../tests/golden/abilities-content.tsv");
    let (failures, not_served) = super::mismatches(&[(content, golden, false)], true, &|_| false);
    assert!(
        failures.is_empty(),
        "{} failures\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(not_served, 0);
}
