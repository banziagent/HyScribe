// SPDX-License-Identifier: AGPL-3.0-or-later

//! The MinIO container `reference/default-install/db.sh up` starts, for the
//! tests that need a store that verifies every signature.

/// The test keys `db.sh` gives the container.
pub const ACCESS_KEY: &str = "hyscribe-test";
/// The secret of [`ACCESS_KEY`].
pub const SECRET_KEY: &str = "reference-only-secret";

/// The file `db.sh up` writes beside the database socket of the test port
/// when `HYSCRIBE_MINIO=on` started the container.
fn endpoint_file() -> String {
    let port = std::env::var("HYSCRIBE_TEST_DB_PORT").unwrap_or_else(|_| "33061".into());
    let tmp = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into());
    format!("{tmp}/hyscribe-db-{port}/minio.endpoint")
}

/// The container's URL. Panics without the file: only a test that
/// [`with_minio`] runs may call it.
pub fn endpoint_url() -> String {
    let file = endpoint_file();
    let url = std::fs::read_to_string(&file);
    let url =
        url.unwrap_or_else(|_| panic!("no {file}: start the databases with HYSCRIBE_MINIO=on"));
    url.trim().to_string()
}

/// Runs `body` when the container is up, and skips it when
/// `db.sh up` left MinIO out.
pub fn with_minio(body: impl FnOnce()) {
    let up = std::path::Path::new(&endpoint_file()).exists();
    Some(body).filter(|_| up).into_iter().for_each(|body| body());
}
