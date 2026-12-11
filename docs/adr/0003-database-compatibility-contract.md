# 0003: Database compatibility contract

- Status: Accepted (2026-10-26, accepted 2026-11-10)
- Date: 2026-10-26

## Context

The core promise is that an existing WordPress database works unchanged and remains usable by PHP WordPress at any time.

## Decision

- HyScribe never alters WordPress core tables or indexes
- All writes must be values PHP WordPress could have written for the same action, including PHP-serialized formats byte for byte
- HyScribe-only state goes in tables named `{prefix}hyscribe_*`, created only when needed and safe to drop
- Writes are refused when `db_version` is newer than the newest supported version
- First run defaults to shadow (read-only) mode

## Consequences

- Some data structures will be less convenient than a native Rust design would choose
- Every write path needs a write-compatibility test against PHP WordPress
- Switching back to PHP WordPress stays a supported, tested operation

## Amendment (2026-12-11): the database upgrade

WordPress 7.2 raises `db_version` from 61833 (every 7.0 and 7.1 release) to 64486. Its schema is unchanged; its upgrade adds the option `wp_random_base`, deletes the options WordPress no longer uses (`can_compress_scripts` among them), sets `db_version` and `db_upgraded`, and the next admin page flushes the rewrite rules and sets `db_upgraded` back.

- HyScribe now writes that upgrade, the rows PHP 7.2's `wp_upgrade()` writes and nothing else (no table or column is touched, and `dbDelta()` is never run over core's tables)
- It runs only when an administrator asks: hs-admin's Database Update Required screen, which PHP shows to anyone and which runs the same upgrade for any caller, or `hyscribe upgrade`; the service never upgrades on its own at start
- Until then a database at 61833 is served as PHP 7.2 serves it: the front end works, and every hs-admin screen that posts nothing redirects to the update screen
- HyScribe writes to databases at 61833 and at 64486, and refuses any other `db_version`
- After the upgrade the site's database is at 7.2's version: switching back to PHP WordPress needs 7.2 or later (PHP 7.1 and older would ask to downgrade or refuse). The README and docs/operators say so
- "Switching back to PHP WordPress stays a supported, tested operation" holds for PHP 7.2 and later once a site was upgraded, and for any PHP 7.0 or later while it was not
