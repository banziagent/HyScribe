// SPDX-License-Identifier: AGPL-3.0-or-later

//! The MinIO container `reference/default-install/db.sh up` starts, for the
//! tests that need a store that verifies every signature.

/// The test keys `db.sh` gives the container.
pub const ACCESS_KEY: &str = "hyscribe-test";
/// The secret of [`ACCESS_KEY`].
pub const SECRET_KEY: &str = "reference-only-secret";

/// The container's URL, from the file `db.sh` writes beside the database
/// socket of the test port. Panics without it: these tests fail, not skip.
pub fn endpoint_url() -> String {
    let port = std::env::var("HYSCRIBE_TEST_DB_PORT").unwrap_or_else(|_| "33061".into());
    let tmp = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into());
    let file = format!("{tmp}/hyscribe-db-{port}/minio.endpoint");
    let url = std::fs::read_to_string(&file);
    let url = url.unwrap_or_else(|_| panic!("no {file}: start the databases with db.sh up"));
    url.trim().to_string()
}
