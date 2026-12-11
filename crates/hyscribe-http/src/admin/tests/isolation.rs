// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `Document-Isolation-Policy` header of WordPress 7.2 on the screens
//! that upload media in the browser, on `wordpress_saves`, as
//! `reference/isolation/golden.sh` recorded PHP's answers.

use sqlx::{Connection as _, Executor as _};

use super::list_search::{hs_uri, loaded};
use super::*;

/// Sets the saved media library mode of user 1, or none.
async fn saved_mode(stored: &str) {
    let db = hyscribe_config::Database {
        name: "wordpress_saves".into(),
        ..hyscribe_testkit::fixture_database()
    };
    let options = sqlx::mysql::MySqlConnectOptions::new()
        .host(&db.host)
        .port(db.port)
        .database(&db.name)
        .username(&db.user)
        .password(db.password.expose());
    let mut conn = sqlx::MySqlConnection::connect_with(&options).await.unwrap();
    let mut sql = "DELETE FROM wp_usermeta WHERE meta_key = 'wp_media_library_mode'".to_string();
    if stored != "-" {
        sql.push_str(&format!(
            "; INSERT INTO wp_usermeta (user_id, meta_key, meta_value) VALUES (1, 'wp_media_library_mode', '{stored}')"
        ));
    }
    conn.execute(sqlx::raw_sql(sqlx::AssertSqlSafe(sql)))
        .await
        .unwrap();
    hyscribe_db::cache::flush(&db);
}

/// The `User-Agent` of a recorded browser.
fn agent(browser: &str) -> &'static str {
    match browser {
        "chrome137" => "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36",
        "chrome136" => "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36",
        "firefox" => "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0",
        _ => "",
    }
}

/// The site editor rows HyScribe leaves to PHP.
const UNPORTED: usize = 6;

/// Each screen answers with the header where PHP does, and with the status
/// it does, for each browser, host, role and saved mode.
#[tokio::test(flavor = "multi_thread")]
async fn the_isolation_header_is_php_s() {
    let _saves = SAVES.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let golden = include_str!("../../../tests/golden/isolation.tsv");
    let (mut compared, mut unported) = (0, 0);
    for role in [
        "administrator",
        "editor",
        "author",
        "contributor",
        "subscriber",
    ] {
        loaded(role).await;
        for line in golden.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f[1] != role {
                continue;
            }
            saved_mode(f[4]).await;
            let (site, cookies) = logged_in("wordpress_saves", dir.path()).await;
            let uri = hs_uri(f[0]);
            let request = axum::http::Request::builder()
                .uri(&uri)
                .header(header::HOST, f[2])
                .header(header::USER_AGENT, agent(f[3]))
                .header(header::COOKIE, &cookies)
                .body(Body::empty())
                .unwrap();
            let response = router(Arc::clone(&site)).oneshot(request).await.unwrap();
            // The site editor's own page is not rendered yet: HyScribe
            // answers 501 and PHP serves it, so there is no response to carry
            // the header.
            if response.status().as_u16() == 501 {
                assert!(f[0].starts_with("site-editor.php"), "{role} {line}");
                unported += 1;
                continue;
            }
            let ours = response
                .headers()
                .get("document-isolation-policy")
                .map_or("-", |value| value.to_str().unwrap());
            assert_eq!(ours, f[6], "{role} {line}");
            assert_eq!(response.status().as_u16().to_string(), f[5], "{role} {line}");
            compared += 1;
        }
    }
    assert_eq!(compared + unported, golden.lines().count());
    assert_eq!((compared, unported), (41 - UNPORTED, UNPORTED));
}
