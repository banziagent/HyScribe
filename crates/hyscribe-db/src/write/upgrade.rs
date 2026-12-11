// SPDX-License-Identifier: AGPL-3.0-or-later

//! The statements of WordPress's database upgrade (`populate_options()` and
//! `maybe_disable_link_manager()` of `wp-admin/includes`), as PHP runs them.

use super::{Table, Write};
use crate::{Bind, DbError, Sql, list};

impl Write<'_> {
    /// The names among `names` that are rows of the options table, in the
    /// database's order, as `populate_options()` reads the options it has.
    pub async fn existing_options(&mut self, names: &[&str]) -> Result<Vec<String>, DbError> {
        let mut sql = Sql::new("SELECT option_name FROM {prefix}options WHERE option_name IN (");
        list(
            &mut sql,
            names.iter().map(|name| Bind::Text((*name).into())),
        );
        let query = sql.query(&self.writer.prefix);
        let rows = self.rows(query).await?;
        rows.iter()
            .map(|row| Ok(super::text(row, "option_name")))
            .collect()
    }

    /// `populate_options()`'s one `INSERT` of the options a site lacks: each
    /// with its serialized value and its autoload.
    pub async fn insert_options(
        &mut self,
        options: &[(&str, Vec<u8>, &str)],
    ) -> Result<u64, DbError> {
        if options.is_empty() {
            return Ok(0);
        }
        let mut sql =
            Sql::new("INSERT INTO {prefix}options (option_name, option_value, autoload) VALUES ");
        for (at, (name, value, autoload)) in options.iter().enumerate() {
            sql.push(if at == 0 { "(?, ?, ?)" } else { ", (?, ?, ?)" });
            sql.bind(Bind::Text((*name).into()));
            sql.bind(Bind::Bytes(value.clone()));
            sql.bind(Bind::Text((*autoload).into()));
        }
        let query = sql.query(&self.writer.prefix);
        self.change(Table::Options, query).await
    }

    /// `populate_options()`'s deletion of the obsolete magpie caches.
    pub async fn delete_magpie_options(&mut self) -> Result<u64, DbError> {
        let query = self
            .sql("DELETE FROM {prefix}options WHERE option_name REGEXP '^rss_[0-9a-f]{32}(_ts)?$'");
        self.change(Table::Options, query).await
    }

    /// Whether the links table has a row, as `maybe_disable_link_manager()`
    /// asks with `SELECT link_id ... LIMIT 1`.
    pub async fn has_links(&mut self) -> Result<bool, DbError> {
        let query = self.sql("SELECT link_id FROM {prefix}links LIMIT 1");
        Ok(self.optional(query).await?.is_some())
    }
}
