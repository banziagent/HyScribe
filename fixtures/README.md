# Fixtures

Generated test data. Never edit by hand; rebuild with the scripts in `reference/`.

## themes

Test fixture themes, embedded by `hyscribe-render` only with its `fixture-themes` feature (`themes/README.md`, Child themes). `themes/<slug>/` is the export of the theme in `reference/themes/fixtures/<slug>/`, made by `reference/themes/export.sh <slug>`; never edit it by hand.

## default-install

The first test target ([docs/TESTING.md](../docs/TESTING.md#first-test-target-default-install)): a WordPress install with nothing changed, one folder per pinned WordPress version.

| File | Contents |
| --- | --- |
| `database.sql` | `mysqldump` of the database, one row per `INSERT` |
| `install.log` | WP-CLI output with the WordPress version and `db_version` |

- Built by `reference/default-install/build.sh [version ...]` (needs Docker or Podman and network access)
- Install answers: site title `HyScribe Default Install`, URL `http://default-install.test`, user `admin`, email `admin@default-install.test`, password `reference-only-password`
- The password is published on purpose so login tests can use it; it protects nothing
- Dates: a build moves the dates it writes so the install reads as made at 2026-10-27 08:08:15 UTC, the 7.1.3 install's time (`reference/default-install/pin-time.php`, `INSTALL_AT`), so tests set around that clock hold on each fixture; the 7.1.5 dump predates this and keeps its own dates
- Salts live in `wp-config.php`, not in the database, so the dumps hold no secrets

| WordPress | `db_version` |
| --- | --- |
| 7.0.0 | 61833 |
| 7.0.7 | 61833 |
| 7.1.3 | 61833 |
| 7.1.5 | 61833 |
| 7.2 | 64486 |
| 7.2-twentytwentyfive | 64486 |
| 7.1.3-upgraded-7.2 | 64486 |

`7.1.3-upgraded-7.2` is the 7.1.3 dump above after WordPress 7.2's database upgrade and the `db_upgraded` step of the next admin page (`build.sh 7.1.3-upgraded-7.2`); its `install.log` shows the `db_version` before and after. `7.2-twentytwentyfive` is the 7.2 dump with Twenty Twenty-Five active instead of Ipsum, as on a site upgraded from 7.0 or 7.1, and its pattern cache in place of Ipsum's (`build.sh 7.2-twentytwentyfive`); it is `db.sh up`'s default and the fixture of the goldens, while `7.2` serves the install and Ipsum goldens.
