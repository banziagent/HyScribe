// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const KEYS: [(&str, &str); 4] = [
    ("STORAGE", "s3"),
    ("STORAGE_BUCKET", "my-bucket"),
    ("STORAGE_REGION", "eu-west-2"),
    ("STORAGE_ACCESS_KEY_ID", "AKIAEXAMPLE"),
];

fn read(pairs: &[(&str, &str)]) -> Result<Storage, ConfigError> {
    let values = pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    storage(&values)
}

/// The keys of a working bucket, `more` added over them.
fn s3(more: &[(&str, &str)]) -> Result<Bucket, ConfigError> {
    let mut pairs = KEYS.to_vec();
    pairs.push(("STORAGE_SECRET_ACCESS_KEY", "s3cr3t"));
    pairs.extend_from_slice(more);
    // A later pair replaces an earlier one.
    match read(&pairs)? {
        Storage::S3(bucket) => Ok(bucket),
        Storage::Local => Err(ConfigError::Missing("STORAGE")),
    }
}

fn refused(more: &[(&str, &str)]) -> String {
    s3(more).unwrap_err().to_string()
}

#[test]
fn uploads_stay_local_by_default() {
    assert_eq!(read(&[]), Ok(Storage::Local));
    assert_eq!(read(&[("STORAGE", "local")]), Ok(Storage::Local));
    assert_eq!(read(&[("STORAGE", "")]), Ok(Storage::Local));
    // Keys left in .env while the site is local are not read.
    assert_eq!(read(&[("STORAGE_BUCKET", "x")]), Ok(Storage::Local));
    assert_eq!(
        read(&[("STORAGE", "ftp")]).unwrap_err().to_string(),
        "STORAGE is invalid: must be local or s3"
    );
}

#[test]
fn a_bucket_with_its_defaults() {
    let bucket = s3(&[]).unwrap();
    assert_eq!(bucket.name, "my-bucket");
    assert_eq!(bucket.prefix.as_str(), "uploads");
    assert_eq!(bucket.region, "eu-west-2");
    assert_eq!((bucket.endpoint, bucket.path_style), (None, false));
    assert_eq!((bucket.public_url, bucket.acl), (None, None));
    assert_eq!(bucket.cache_control, DEFAULT_CACHE_CONTROL);
    assert!(!bucket.allow_private_endpoint);
    assert_eq!(
        bucket.credentials,
        Credentials::Keys {
            access_key_id: "AKIAEXAMPLE".into(),
            secret_access_key: Secret::new("s3cr3t"),
            session_token: None,
        }
    );
}

#[test]
fn every_key_is_read() {
    let bucket = s3(&[
        ("STORAGE_PREFIX", "site/uploads"),
        ("STORAGE_ENDPOINT", "https://abc.r2.cloudflarestorage.com"),
        ("STORAGE_REGION", "auto"),
        ("STORAGE_SESSION_TOKEN", "tok"),
        ("STORAGE_PUBLIC_URL", "https://cdn.example.com/media/"),
        ("STORAGE_ACL", "public-read"),
        ("STORAGE_CACHE_CONTROL", "public, max-age=60"),
    ])
    .unwrap();
    assert_eq!(bucket.prefix.as_str(), "site/uploads");
    assert_eq!(
        bucket.endpoint.as_deref(),
        Some("https://abc.r2.cloudflarestorage.com")
    );
    // An endpoint makes the addressing path style unless it is told not to.
    assert!(bucket.path_style);
    assert_eq!(bucket.region, "auto");
    assert_eq!(
        bucket.public_url.as_deref(),
        Some("https://cdn.example.com/media")
    );
    assert_eq!(bucket.acl.as_deref(), Some("public-read"));
    assert_eq!(bucket.cache_control, "public, max-age=60");
    let Credentials::Keys { session_token, .. } = bucket.credentials else {
        panic!("keys");
    };
    assert_eq!(session_token, Some(Secret::new("tok")));
    let hosted = s3(&[
        ("STORAGE_ENDPOINT", "https://s3.example.com"),
        ("STORAGE_PATH_STYLE", "no"),
    ]);
    assert!(!hosted.unwrap().path_style);
    assert!(s3(&[("STORAGE_PATH_STYLE", "yes")]).unwrap().path_style);
    assert_eq!(s3(&[("STORAGE_ACL", "none")]).unwrap().acl, None);
}

#[test]
fn the_host_role_stands_for_keys() {
    let pairs = [
        ("STORAGE", "s3"),
        ("STORAGE_BUCKET", "my-bucket"),
        ("STORAGE_REGION", "us-east-1"),
        ("STORAGE_CREDENTIALS", "instance"),
    ];
    let Ok(Storage::S3(bucket)) = read(&pairs) else {
        panic!("a bucket");
    };
    assert_eq!(bucket.credentials, Credentials::Instance);
    for key in [
        "STORAGE_ACCESS_KEY_ID",
        "STORAGE_SECRET_ACCESS_KEY",
        "STORAGE_SESSION_TOKEN",
    ] {
        let mut set = pairs.to_vec();
        set.push((key, "x"));
        assert_eq!(
            read(&set).unwrap_err().to_string(),
            format!(
                "{key} is invalid: is set with STORAGE_CREDENTIALS=instance, which uses the host's role"
            )
        );
    }
    let mut keys = pairs.to_vec();
    keys.push(("STORAGE_CREDENTIALS", "role"));
    assert_eq!(
        read(&keys).unwrap_err().to_string(),
        "STORAGE_CREDENTIALS is invalid: must be keys or instance"
    );
}

#[test]
fn missing_keys_are_named() {
    for (key, message) in [
        ("STORAGE_BUCKET", "STORAGE_BUCKET is not set"),
        ("STORAGE_REGION", "STORAGE_REGION is not set"),
        ("STORAGE_ACCESS_KEY_ID", "STORAGE_ACCESS_KEY_ID is not set"),
        (
            "STORAGE_SECRET_ACCESS_KEY",
            "STORAGE_SECRET_ACCESS_KEY is not set",
        ),
    ] {
        let pairs = [
            ("STORAGE", "s3"),
            ("STORAGE_BUCKET", "my-bucket"),
            ("STORAGE_REGION", "eu-west-2"),
            ("STORAGE_ACCESS_KEY_ID", "id"),
            ("STORAGE_SECRET_ACCESS_KEY", "secret"),
        ];
        let without: Vec<_> = pairs.into_iter().filter(|(name, _)| *name != key).collect();
        assert_eq!(read(&without).unwrap_err().to_string(), message);
    }
}

#[test]
fn bad_values_stop_the_start_and_never_show_the_value() {
    for (more, message) in [
        (
            ("STORAGE_BUCKET", "My_Bucket"),
            "STORAGE_BUCKET is invalid: must be 3 to 63 lower case letters, digits, dots and hyphens",
        ),
        (
            ("STORAGE_REGION", "eu west"),
            "STORAGE_REGION is invalid: must be a region name such as us-east-1",
        ),
        (
            ("STORAGE_REGION", &"r".repeat(33)),
            "STORAGE_REGION is invalid: must be a region name such as us-east-1",
        ),
        (
            ("STORAGE_PREFIX", "../x"),
            "STORAGE_PREFIX is invalid: must be folder names joined by /, with none at either end and no hidden or empty name",
        ),
        (
            ("STORAGE_PREFIX", "/x"),
            "STORAGE_PREFIX is invalid: must be folder names joined by /, with none at either end and no hidden or empty name",
        ),
        (
            ("STORAGE_ENDPOINT", "s3.example.com"),
            "STORAGE_ENDPOINT is invalid: must be an https: URL with a host and an optional port, and nothing after it",
        ),
        (
            ("STORAGE_ENDPOINT", "https://s3.example.com/bucket"),
            "STORAGE_ENDPOINT is invalid: must be an https: URL with a host and an optional port, and nothing after it",
        ),
        (
            ("STORAGE_ENDPOINT", "http://minio:9000"),
            "STORAGE_ENDPOINT is invalid: plain http: is accepted only for localhost or a private address, with STORAGE_ALLOW_PRIVATE_ENDPOINT=yes",
        ),
        (
            ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "maybe"),
            "STORAGE_ALLOW_PRIVATE_ENDPOINT is invalid: must be true or false",
        ),
        (
            ("STORAGE_PATH_STYLE", "maybe"),
            "STORAGE_PATH_STYLE is invalid: must be true or false",
        ),
        (
            ("STORAGE_ACCESS_KEY_ID", "has space"),
            "STORAGE_ACCESS_KEY_ID is invalid: must be printable characters with no space",
        ),
        (
            ("STORAGE_SECRET_ACCESS_KEY", "line\nbreak"),
            "STORAGE_SECRET_ACCESS_KEY is invalid: must be printable characters with no space",
        ),
        (
            ("STORAGE_SESSION_TOKEN", &"t".repeat(2049)),
            "STORAGE_SESSION_TOKEN is invalid: must be printable characters with no space",
        ),
        (
            ("STORAGE_PUBLIC_URL", "http://cdn.example.com"),
            "STORAGE_PUBLIC_URL is invalid: must be an https: URL",
        ),
        (
            ("STORAGE_PUBLIC_URL", "https://"),
            "STORAGE_PUBLIC_URL is invalid: must be a URL with a host and an optional path, no query, fragment or user",
        ),
        (
            ("STORAGE_PUBLIC_URL", "https://cdn.example.com?x=1"),
            "STORAGE_PUBLIC_URL is invalid: must be a URL with a host and an optional path, no query, fragment or user",
        ),
        (
            ("STORAGE_PUBLIC_URL", "https://user@cdn.example.com"),
            "STORAGE_PUBLIC_URL is invalid: must be a URL with a host and an optional path, no query, fragment or user",
        ),
        (
            ("STORAGE_PUBLIC_URL", "https://cdn.example.com/a b"),
            "STORAGE_PUBLIC_URL is invalid: must be a URL with a host and an optional path, no query, fragment or user",
        ),
        (
            ("STORAGE_ACL", "world-write"),
            "STORAGE_ACL is invalid: must be none, public-read, private, authenticated-read, bucket-owner-read or bucket-owner-full-control",
        ),
        (
            ("STORAGE_CACHE_CONTROL", "a\r\nb: c"),
            "STORAGE_CACHE_CONTROL is invalid: must be a Cache-Control value of printable characters",
        ),
        (
            ("STORAGE_CACHE_CONTROL", &"c".repeat(257)),
            "STORAGE_CACHE_CONTROL is invalid: must be a Cache-Control value of printable characters",
        ),
    ] {
        let message_has_no_value = !message.contains(more.1) || more.1.len() < 4;
        assert_eq!(refused(&[more]), message, "{more:?}");
        assert!(message_has_no_value, "{more:?}");
    }
}

#[test]
fn plain_http_needs_the_operators_word_and_a_private_address() {
    let local = [
        ("STORAGE_ENDPOINT", "http://127.0.0.1:9000"),
        ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "yes"),
    ];
    let bucket = s3(&local).unwrap();
    assert!(bucket.allow_private_endpoint && bucket.path_style);
    assert!(s3(&[("STORAGE_ENDPOINT", "http://127.0.0.1:9000")]).is_err());
    let public = [
        ("STORAGE_ENDPOINT", "http://8.8.8.8"),
        ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "yes"),
    ];
    assert!(s3(&public).is_err());
    // The public URL may be plain HTTP on the same terms.
    let plain = [
        ("STORAGE_PUBLIC_URL", "http://127.0.0.1:9000/b"),
        ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "yes"),
    ];
    assert_eq!(
        s3(&plain).unwrap().public_url.as_deref(),
        Some("http://127.0.0.1:9000/b")
    );
    let not_a_url = [
        ("STORAGE_PUBLIC_URL", "ftp://x"),
        ("STORAGE_ALLOW_PRIVATE_ENDPOINT", "yes"),
    ];
    assert!(s3(&not_a_url).is_err());
}

#[test]
fn secrets_never_print() {
    let bucket = s3(&[("STORAGE_SESSION_TOKEN", "t0ken-value")]).unwrap();
    let shown = format!("{bucket:?}");
    assert!(!shown.contains("s3cr3t") && !shown.contains("t0ken-value"));
    assert!(shown.contains("redacted"));
}
