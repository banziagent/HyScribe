// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use hyscribe_storage::minio::{ACCESS_KEY, SECRET_KEY, endpoint_url, with_minio};

use super::*;

fn config(more: &[(&str, &str)]) -> Config {
    let mut values: HashMap<String, String> = [
        ("DB_NAME", "wordpress"),
        ("DB_USER", "wp"),
        ("STORAGE", "s3"),
        ("STORAGE_REGION", "us-east-1"),
        ("STORAGE_ENDPOINT", ""),
        ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "yes"),
        ("STORAGE_ACCESS_KEY_ID", ACCESS_KEY),
        ("STORAGE_SECRET_ACCESS_KEY", SECRET_KEY),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect();
    values.insert("STORAGE_ENDPOINT".into(), endpoint_url());
    values.extend(
        more.iter()
            .map(|(key, value)| (key.to_string(), value.to_string())),
    );
    hyscribe_config::from_map(&values).unwrap()
}

/// A bucket of its own, made as an operator would before a check.
fn bucket(name: &str) -> Config {
    let config = config(&[("STORAGE_BUCKET", name)]);
    let Storage::S3(bucket) = &config.storage else {
        panic!("s3");
    };
    // The bucket may exist from an earlier run.
    let _ = client(bucket).unwrap().create_bucket();
    config
}

#[test]
fn a_local_site_has_nothing_to_check() {
    let config = hyscribe_config::from_map(
        &[("DB_NAME", "wordpress"), ("DB_USER", "wp")]
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect(),
    )
    .unwrap();
    let reply = check(&config, 1).unwrap();
    assert_eq!(reply.code, 0);
    assert!(reply.text.starts_with("STORAGE is local"));
}

#[test]
fn a_working_bucket_passes_in_proxy_mode() {
    with_minio(|| {
        let config = bucket("check-proxy");
        let reply = check(&config, 2).unwrap();
        assert_eq!(reply.code, 0, "{}", reply.text);
        assert_eq!(
            reply.text,
            "STORAGE is s3: bucket check-proxy in us-east-1, proxy mode\n\
             write: ok (23 bytes)\nhead: ok (size matches)\nread: ok (a range of the object)\n\
             list: ok (the probe is listed)\ndelete: ok (removed)\ndeleted: ok (the probe is gone)\n\
             The store works.\n"
        );
    });
}

#[test]
fn a_public_url_that_does_not_serve_the_probe_fails_the_check() {
    with_minio(|| {
        // The container's objects are private, so its own URL is a public URL that answers 403.
        let url = endpoint_url();
        let public = format!("{url}/check-public");
        let config = config(&[
            ("STORAGE_BUCKET", "check-public"),
            ("STORAGE_PUBLIC_URL", &public),
        ]);
        let Storage::S3(made) = &config.storage else {
            panic!("s3");
        };
        let _ = client(made).unwrap().create_bucket();
        let reply = check(&config, 3).unwrap();
        assert_eq!(reply.code, 1);
        assert!(reply.text.contains("public URL mode"));
        assert!(
            reply.text.contains("public URL: failed (status 403)"),
            "{}",
            reply.text
        );
        assert!(
            reply
                .text
                .ends_with("The store does not work as the uploads need.\n")
        );
    });
}

#[test]
fn a_wrong_secret_or_missing_bucket_is_reported_without_the_secret() {
    with_minio(|| {
        let wrong = config(&[
            ("STORAGE_BUCKET", "check-proxy"),
            ("STORAGE_SECRET_ACCESS_KEY", "not-the-secret"),
        ]);
        let reply = check(&wrong, 4).unwrap();
        assert_eq!(reply.code, 1);
        assert!(
            reply
                .text
                .contains("write: failed (status 403, SignatureDoesNotMatch)"),
            "{}",
            reply.text
        );
        assert!(!reply.text.contains("not-the-secret") && !reply.text.contains(SECRET_KEY));
        let missing = config(&[("STORAGE_BUCKET", "check-no-such")]);
        let reply = check(&missing, 5).unwrap();
        assert!(
            reply
                .text
                .contains("write: failed (status 404, NoSuchBucket)"),
            "{}",
            reply.text
        );
    });
}

#[test]
fn the_hosts_role_is_not_available_yet() {
    with_minio(|| {
        let config = config(&[
            ("STORAGE_BUCKET", "check-proxy"),
            ("STORAGE_CREDENTIALS", "instance"),
            ("STORAGE_ACCESS_KEY_ID", ""),
            ("STORAGE_SECRET_ACCESS_KEY", ""),
        ]);
        assert_eq!(
            check(&config, 6).err().as_deref(),
            Some("STORAGE_CREDENTIALS=instance is not available yet")
        );
    });
}

#[test]
fn an_endpoint_the_client_refuses_is_reported_without_it() {
    with_minio(|| {
        let mut config = config(&[("STORAGE_BUCKET", "check-proxy")]);
        let Storage::S3(bucket) = &mut config.storage else {
            panic!("s3");
        };
        bucket.endpoint = Some("http://8.8.8.8".into());
        assert_eq!(
            client(bucket).err().as_deref(),
            Some("STORAGE_ENDPOINT cannot be used")
        );
    });
}
