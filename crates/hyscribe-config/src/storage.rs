// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where uploads are kept (ADR 0029): the `STORAGE_*` keys.

use std::collections::HashMap;

use hyscribe_storage::Prefix;
use hyscribe_storage::http::{Endpoint, EndpointError};
use hyscribe_storage::s3::valid_bucket;

use crate::{ConfigError, Secret, boolean, invalid};

/// The default `Cache-Control` of an upload: names are unique, so a file
/// never changes under its name.
pub const DEFAULT_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

/// The canned ACLs a request may carry.
const ACLS: [&str; 5] = [
    "public-read",
    "private",
    "authenticated-read",
    "bucket-owner-read",
    "bucket-owner-full-control",
];

/// `STORAGE`: where uploads are kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Storage {
    /// The uploads folder, as before.
    Local,
    /// A bucket of an S3 API store.
    S3(Bucket),
}

/// How requests to the store are signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Credentials {
    /// `STORAGE_ACCESS_KEY_ID`, `STORAGE_SECRET_ACCESS_KEY` and, for
    /// temporary ones, `STORAGE_SESSION_TOKEN`.
    Keys {
        /// The access key id.
        access_key_id: String,
        /// The secret access key.
        secret_access_key: Secret,
        /// The session token.
        session_token: Option<Secret>,
    },
    /// The role of the host the service runs on.
    Instance,
}

/// A bucket and how to reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bucket {
    /// `STORAGE_BUCKET`.
    pub name: String,
    /// `STORAGE_PREFIX`: the key prefix of uploads, `uploads` by default.
    pub prefix: Prefix,
    /// `STORAGE_REGION`: `auto` for R2.
    pub region: String,
    /// `STORAGE_ENDPOINT`: the store's base URL; none for AWS.
    pub endpoint: Option<String>,
    /// `STORAGE_PATH_STYLE`: the bucket in the path, not the host. Default
    /// on when there is an endpoint, off for AWS.
    pub path_style: bool,
    /// `STORAGE_CREDENTIALS` and the keys.
    pub credentials: Credentials,
    /// `STORAGE_PUBLIC_URL`: where visitors fetch uploads from, none for
    /// proxy mode, where HyScribe serves them.
    pub public_url: Option<String>,
    /// `STORAGE_ACL`: a canned ACL, none by default.
    pub acl: Option<String>,
    /// `STORAGE_CACHE_CONTROL`.
    pub cache_control: String,
    /// `STORAGE_ALLOW_PRIVATE_ENDPOINT`: accepts a plain HTTP endpoint on
    /// the operator's own network.
    pub allow_private_endpoint: bool,
}

/// `STORAGE_PUBLIC_URL` as one base URL without a trailing slash, over
/// HTTPS, or plain HTTP where the operator allowed a private endpoint.
fn public_url(url: &str, allow_plain: bool) -> Result<String, ConfigError> {
    let key = "STORAGE_PUBLIC_URL";
    let rest = match url.strip_prefix("https://") {
        Some(rest) => rest,
        None if allow_plain => url.strip_prefix("http://").unwrap_or_default(),
        None => return Err(invalid(key, "must be an https: URL")),
    };
    let host = rest.split('/').next().unwrap_or_default();
    let graphic = |byte: u8| byte.is_ascii_graphic() && !b"?#\\@".contains(&byte);
    let valid = !host.is_empty() && !host.starts_with(['.', ':']) && rest.bytes().all(graphic);
    match valid {
        true => Ok(url.trim_end_matches('/').to_string()),
        false => Err(invalid(
            key,
            "must be a URL with a host and an optional path, no query, fragment or user",
        )),
    }
}

/// A secret value: printable ASCII with no space, at most 2048 bytes.
fn secret(key: &'static str, value: &str) -> Result<String, ConfigError> {
    let valid = value.len() <= 2048 && value.bytes().all(|byte| byte.is_ascii_graphic());
    match valid {
        true => Ok(value.to_string()),
        false => Err(invalid(key, "must be printable characters with no space")),
    }
}

/// The storage keys of `values`, which may lack every other key.
pub fn storage(values: &HashMap<String, String>) -> Result<Storage, ConfigError> {
    let get = |key: &str| {
        values
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    };
    match get("STORAGE") {
        None | Some("local") => return Ok(Storage::Local),
        Some("s3") => {}
        Some(_) => return Err(invalid("STORAGE", "must be local or s3")),
    }
    let required = |key: &'static str| get(key).ok_or(ConfigError::Missing(key));
    let name = required("STORAGE_BUCKET")?;
    if !valid_bucket(name) {
        return Err(invalid(
            "STORAGE_BUCKET",
            "must be 3 to 63 lower case letters, digits, dots and hyphens",
        ));
    }
    let region = required("STORAGE_REGION")?;
    let region_name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    if region.len() > 32 || !region.bytes().all(region_name) {
        return Err(invalid(
            "STORAGE_REGION",
            "must be a region name such as us-east-1",
        ));
    }
    let prefix = get("STORAGE_PREFIX").unwrap_or("uploads");
    let prefix = Prefix::new(prefix).ok_or_else(|| {
        invalid(
            "STORAGE_PREFIX",
            "must be folder names joined by /, with none at either end and no hidden or empty name",
        )
    })?;
    let allow_private_endpoint = boolean(
        get("STORAGE_ALLOW_PRIVATE_ENDPOINT"),
        "STORAGE_ALLOW_PRIVATE_ENDPOINT",
        false,
    )?;
    let endpoint = get("STORAGE_ENDPOINT");
    if let Some(url) = endpoint {
        Endpoint::parse(url, allow_private_endpoint).map_err(|err| match err {
            EndpointError::Syntax => invalid(
                "STORAGE_ENDPOINT",
                "must be an https: URL with a host and an optional port, and nothing after it",
            ),
            EndpointError::Plain => invalid(
                "STORAGE_ENDPOINT",
                "plain http: is accepted only for localhost or a private address, with STORAGE_ALLOW_PRIVATE_ENDPOINT=yes",
            ),
        })?;
    }
    let path_style = boolean(
        get("STORAGE_PATH_STYLE"),
        "STORAGE_PATH_STYLE",
        endpoint.is_some(),
    )?;
    let credentials = match get("STORAGE_CREDENTIALS") {
        None | Some("keys") => Credentials::Keys {
            access_key_id: secret("STORAGE_ACCESS_KEY_ID", required("STORAGE_ACCESS_KEY_ID")?)?,
            secret_access_key: Secret::new(secret(
                "STORAGE_SECRET_ACCESS_KEY",
                required("STORAGE_SECRET_ACCESS_KEY")?,
            )?),
            session_token: match get("STORAGE_SESSION_TOKEN") {
                Some(token) => Some(Secret::new(secret("STORAGE_SESSION_TOKEN", token)?)),
                None => None,
            },
        },
        Some("instance") => {
            let keys = [
                "STORAGE_ACCESS_KEY_ID",
                "STORAGE_SECRET_ACCESS_KEY",
                "STORAGE_SESSION_TOKEN",
            ];
            if let Some(key) = keys.into_iter().find(|key| get(key).is_some()) {
                return Err(invalid(
                    key,
                    "is set with STORAGE_CREDENTIALS=instance, which uses the host's role",
                ));
            }
            Credentials::Instance
        }
        Some(_) => return Err(invalid("STORAGE_CREDENTIALS", "must be keys or instance")),
    };
    let public_url = match get("STORAGE_PUBLIC_URL") {
        Some(url) => Some(public_url(url, allow_private_endpoint)?),
        None => None,
    };
    let acl = match get("STORAGE_ACL") {
        None | Some("none") => None,
        Some(acl) if ACLS.contains(&acl) => Some(acl.to_string()),
        Some(_) => {
            return Err(invalid(
                "STORAGE_ACL",
                "must be none, public-read, private, authenticated-read, bucket-owner-read or bucket-owner-full-control",
            ));
        }
    };
    let cache_control = get("STORAGE_CACHE_CONTROL").unwrap_or(DEFAULT_CACHE_CONTROL);
    let header = |byte: u8| byte == b' ' || byte.is_ascii_graphic();
    if cache_control.len() > 256 || !cache_control.bytes().all(header) {
        return Err(invalid(
            "STORAGE_CACHE_CONTROL",
            "must be a Cache-Control value of printable characters",
        ));
    }
    Ok(Storage::S3(Bucket {
        name: name.to_string(),
        prefix,
        region: region.to_string(),
        endpoint: endpoint.map(String::from),
        path_style,
        credentials,
        public_url,
        acl,
        cache_control: cache_control.to_string(),
        allow_private_endpoint,
    }))
}

#[cfg(test)]
mod tests;
