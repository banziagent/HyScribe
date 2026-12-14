// SPDX-License-Identifier: AGPL-3.0-or-later

//! `hyscribe storage`: the store the uploads are kept in (ADR 0029).

use std::sync::Arc;

use hyscribe_config::Config;
use hyscribe_config::storage::{Bucket, Credentials, Storage};
use hyscribe_fetch::{System, host_roots};
use hyscribe_storage::http::{Limits, Transport};
use hyscribe_storage::s3::{S3, endpoint};
use hyscribe_storage::{check, public};

use crate::Reply;

/// The client of `bucket`, which signs with its keys.
pub(crate) fn client(bucket: &Bucket) -> Result<S3, String> {
    let Credentials::Keys {
        access_key_id,
        secret_access_key,
        session_token,
    } = &bucket.credentials
    else {
        return Err("STORAGE_CREDENTIALS=instance is not available yet".into());
    };
    let credentials = hyscribe_storage::Credentials {
        access_key: access_key_id.clone(),
        secret: hyscribe_storage::Secret::new(secret_access_key.expose().to_string()),
        token: session_token
            .as_ref()
            .map(|token| hyscribe_storage::Secret::new(token.expose().to_string())),
    };
    let url = bucket.endpoint.as_deref();
    let names = (bucket.name.as_str(), bucket.region.as_str());
    let at = endpoint(url, names, bucket.path_style, bucket.allow_private_endpoint)
        .map_err(|_| "STORAGE_ENDPOINT cannot be used".to_string())?;
    let transport = Transport::new(at, host_roots(), Arc::new(System), Limits::default());
    let names = (bucket.name.clone(), bucket.region.clone());
    Ok(S3::new(
        transport,
        names,
        bucket.path_style,
        Arc::new(credentials),
    ))
}

/// The uploads of `config` (ADR 0029): the folder `dir`, or the bucket.
pub(crate) fn uploads(
    config: &Config,
    dir: std::path::PathBuf,
) -> Result<hyscribe_http::Uploads, String> {
    let Storage::S3(bucket) = &config.storage else {
        return Ok(hyscribe_http::Uploads::new(
            dir,
            config.upload_max_size,
            config.image_limits,
        ));
    };
    let objects = Arc::new(client(bucket)?);
    Ok(hyscribe_http::Uploads::bucket(
        objects,
        bucket,
        config.upload_max_size,
        config.image_limits,
    ))
}

/// Whether the address uploads are fetched from is not the one the last
/// start used (a bucket's public URL, or none), remembered in `marker`: the
/// cached pages hold the old address.
pub(crate) fn address_changed(config: &Config, marker: &std::path::Path) -> bool {
    let now = match &config.storage {
        Storage::S3(bucket) => bucket.public_url.clone().unwrap_or_default(),
        Storage::Local => String::new(),
    };
    let before = std::fs::read_to_string(marker).unwrap_or_default();
    let changed = before != now;
    if changed {
        let folder = marker.parent().map(std::fs::create_dir_all);
        if let Err(error) = folder
            .unwrap_or(Ok(()))
            .and_then(|()| std::fs::write(marker, &now))
        {
            eprintln!("cannot write the uploads address kept in cache/: {error}");
        }
    }
    changed
}

/// `hyscribe storage check`: the probe object put, read, listed and
/// deleted, and the public URL asked for it; exit 1 when a step fails.
pub(crate) fn check(config: &Config, stamp: u64) -> Result<Reply, String> {
    let Storage::S3(bucket) = &config.storage else {
        return Ok(Reply::text(
            "STORAGE is local: the uploads are kept in the uploads folder, nothing to check.\n"
                .into(),
        ));
    };
    let store = client(bucket)?;
    let asked = |path: &str| {
        let given = (
            host_roots(),
            Arc::new(System) as Arc<dyn hyscribe_fetch::Net>,
        );
        let base = bucket.public_url.as_deref().unwrap_or_default();
        public::fetch(base, path, given, bucket.allow_private_endpoint)
    };
    let fetch: Option<&dyn Fn(&str) -> Result<Vec<u8>, hyscribe_storage::Error>> =
        bucket.public_url.as_ref().map(|_| &asked as _);
    let report = check::run(&store, &bucket.prefix, stamp, fetch);
    let head = format!(
        "STORAGE is s3: bucket {} in {}, {}\n",
        bucket.name,
        bucket.region,
        match bucket.public_url {
            Some(_) => "public URL mode",
            None => "proxy mode",
        }
    );
    let tail = match report.passed() {
        true => "The store works.\n",
        false => "The store does not work as the uploads need.\n",
    };
    Ok(Reply {
        text: format!("{head}{}{tail}", report.text()),
        code: u8::from(!report.passed()),
    })
}

#[cfg(test)]
mod tests;
