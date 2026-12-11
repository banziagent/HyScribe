// SPDX-License-Identifier: AGPL-3.0-or-later

//! `hyscribe upgrade`: the database upgrade WordPress 7.2 runs from
//! `wp-admin/upgrade.php`, for operators who want it done from the command
//! line (OQ-98). The service never upgrades on its own.

use hyscribe_config::Config;
use hyscribe_db::{DB_VERSION, Writer};
use hyscribe_write::options::get_option;
use hyscribe_write::upgrade::{Upgraded, upgrade};

/// Upgrades the site's database to WordPress 7.2's `db_version`, in one
/// action, and says what was done.
pub(crate) fn run(config: &Config) -> Result<String, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(crate::failed("cannot start the runtime".into()))?;
    runtime.block_on(async {
        let writer = Writer::open(&config.database, config.mode).await;
        let writer = writer.map_err(|err| format!("cannot open the writer: {err}"))?;
        let Some(writer) = writer else {
            return Err("shadow mode writes nothing: set MODE=primary to upgrade".to_string());
        };
        let mut write = writer
            .begin()
            .await
            .map_err(|err| format!("cannot upgrade: {err}"))?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_secs()).unwrap_or_default()
            });
        let done = upgrade(&mut write, now)
            .await
            .map_err(|err| format!("the upgrade failed and changed nothing: {err:?}"))?;
        let version = get_option(&mut write, "db_version").await;
        let version = version.map_err(|err| format!("cannot read db_version: {err}"))?;
        write
            .commit()
            .await
            .map_err(|err| format!("the upgrade failed and changed nothing: {err}"))?;
        Ok(match done {
            Upgraded::Current => {
                format!("The database is already at db_version {DB_VERSION}: nothing to upgrade.\n")
            }
            Upgraded::From(old) => format!(
                "Upgraded the database from db_version {old} to {}.\n\
                 The next hs-admin page flushes the rewrite rules.\n\
                 Switching back to PHP WordPress now needs WordPress 7.2 or later.\n",
                String::from_utf8_lossy(&version.to_php_string())
            ),
        })
    })
}
