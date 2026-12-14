// SPDX-License-Identifier: AGPL-3.0-or-later

//! Uploads (MVP 6.2): `_wp_handle_upload()`, the attachment
//! `media_handle_upload()` and the REST API insert, and the sizes and
//! metadata of `wp_generate_attachment_metadata()`, made on the image
//! worker pool (ADR 0015). A file is written under a temporary name and
//! then linked to its own, so a crash leaves no half file, and never
//! outside the uploads folder. What is not ported (ADR 0020: audio and
//! video getID3 reads in depth, a type libmagic gives two ways) is answered
//! 501, and the file it wrote is deleted.

use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::body::Bytes;
use hyscribe_image::codec::Limits;
use hyscribe_image::hooks::Hooks;
use hyscribe_image::pool::Pool;
use hyscribe_image::subsizes::{Generated, Upload, wp_generate_attachment_metadata};
use hyscribe_image::upload::{wp_check_filetype_and_ext, wp_unique_filename};
use hyscribe_phpser::{Key, Value, is_empty_string};

use crate::Site;

pub(crate) mod attach;
pub(crate) mod range;
mod remote;
pub(crate) mod serve;
mod store;
pub mod sync;

use remote::Remote;
use store::{Fault, Local, Store};

/// How many times an upload is numbered past names a bucket says are taken.
const TAKEN_TRIES: u32 = 8;

/// `UPLOAD_ERR_INI_SIZE`'s message: the file is over `UPLOAD_MAX_SIZE`.
const TOO_LARGE: &str = "The uploaded file exceeds the upload_max_filesize directive in php.ini.";

/// The header that names a new attachment, so a client can resume its sizes.
pub(crate) const ATTACHMENT_ID: &str = "x-wp-upload-attachment-id";

/// `UPLOAD_ERR_NO_FILE`'s message: a file field sent without a file.
const NO_FILE: &str = "No file was uploaded.";

/// `_wp_handle_upload()`'s refusal of an empty file.
const EMPTY: &str = "File is empty. Please upload something more substantial. This error could also be caused by uploads being disabled in your php.ini file or by post_max_size being defined as smaller than upload_max_filesize in php.ini.";

/// `_wp_handle_upload()`'s refusal of a type not allowed.
const NOT_ALLOWED: &str = "Sorry, you are not allowed to upload this file type.";

/// WordPress's upload hook points under their names (docs/EXTENSIONS.md);
/// each default changes nothing, and `add_attachment` reaches the
/// extensions (`hyscribe_model::hooks`).
/// The image hooks are `hyscribe-image`'s.
pub trait UploadHooks: Hooks + Send + Sync {
    /// `wp_handle_upload_prefilter`: the file as `$_FILES` gives it; an
    /// `error` refuses it.
    fn wp_handle_upload_prefilter(&self, file: Sent) -> Sent {
        file
    }

    /// `wp_handle_sideload_prefilter`, for a file sent as the body.
    fn wp_handle_sideload_prefilter(&self, file: Sent) -> Sent {
        file
    }

    /// `wp_handle_upload`: the file written, its URL and type, and the
    /// context, `upload` or `sideload`. The file stays where it was written.
    fn wp_handle_upload(&self, upload: Handled, _context: &str) -> Handled {
        upload
    }

    /// `wp_upload_bits`: the name and bytes of a file `wp_upload_bits()`
    /// writes; an error message stops it.
    fn wp_upload_bits(&self, _name: &str, _bits: &[u8]) -> Option<String> {
        None
    }

    /// `attachment_thumbnail_args`: the arguments of the attachment made of
    /// an audio or video file's cover picture, and the picture's file;
    /// the file's metadata is not given.
    fn attachment_thumbnail_args(
        &self,
        args: hyscribe_write::posts::PostArgs,
        _uploaded: &Handled,
    ) -> hyscribe_write::posts::PostArgs {
        args
    }

    /// `add_attachment`: an attachment was inserted.
    fn add_attachment(&self, id: u64) {
        hyscribe_model::hooks::do_action("add_attachment", &[&id]);
    }
}

/// No hook attached.
pub struct NoHooks;

impl Hooks for NoHooks {}

impl UploadHooks for NoHooks {}

/// The uploads folder and what uploads are held to.
pub struct Uploads {
    store: Arc<dyn Store>,
    place: Place,
    max_size: u64,
    limits: Limits,
    pool: Pool,
    hooks: Arc<dyn UploadHooks>,
    /// With a bucket, the folder the personal data exports are kept in.
    exports: Option<Arc<Local>>,
}

/// Where the files of the uploads are, for what serves them.
pub(crate) enum Place {
    /// The uploads folder of the installation.
    Folder(Arc<Local>),
    /// A bucket.
    Bucket(Arc<Remote>),
}

impl std::fmt::Debug for Uploads {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Uploads")
            .field("dir", &String::from_utf8_lossy(&self.basedir()))
            .finish()
    }
}

impl Uploads {
    /// Uploads into `dir`, of at most `max_size` bytes, their images
    /// decoded within `limits` by a worker for each CPU.
    pub fn new(dir: PathBuf, max_size: u64, limits: hyscribe_config::ImageLimits) -> Uploads {
        let local = Arc::new(Local::new(dir));
        Uploads::kept(Place::Folder(Arc::clone(&local)), local, max_size, limits)
    }

    /// Uploads into the bucket of `storage` (ADR 0029), `objects` reaching
    /// it, with the limits of `new`.
    pub fn bucket(
        objects: Arc<dyn hyscribe_storage::Objects>,
        storage: &hyscribe_config::storage::Bucket,
        max_size: u64,
        limits: hyscribe_config::ImageLimits,
    ) -> Uploads {
        let put = (storage.cache_control.clone(), storage.acl.clone());
        let named = (storage.name.as_str(), storage.prefix.clone());
        let remote = Remote::new(objects, named, put, storage.public_url.clone());
        let remote = Arc::new(remote);
        Uploads::kept(Place::Bucket(Arc::clone(&remote)), remote, max_size, limits)
    }

    /// The uploads kept in `store`, at `place`.
    fn kept(
        place: Place,
        store: Arc<dyn Store>,
        max_size: u64,
        limits: hyscribe_config::ImageLimits,
    ) -> Uploads {
        let workers = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        Uploads {
            store,
            place,
            max_size,
            limits: Limits {
                bytes: limits.bytes,
                width: limits.width,
                height: limits.height,
                area: limits.area,
                memory: limits.memory,
            },
            pool: Pool::new(workers, workers * 4),
            hooks: Arc::new(NoHooks),
            exports: None,
        }
    }

    /// With a bucket, the personal data exports stay in `dir` on this
    /// machine: they are never put in the bucket or sent there.
    #[must_use]
    pub fn with_exports_in(mut self, dir: PathBuf) -> Uploads {
        self.exports = Some(Arc::new(Local::new(dir)));
        self
    }

    /// `wp_upload_dir()`'s `basedir`.
    pub(crate) fn basedir(&self) -> Vec<u8> {
        self.store.basedir()
    }

    /// `UPLOAD_MAX_SIZE`.
    pub(crate) fn max_size(&self) -> u64 {
        self.max_size
    }

    /// `wp_filesize()` of `file` when `is_readable()`, else none; `None`
    /// for a file outside the folder.
    pub(crate) fn file_size(&self, file: &[u8]) -> Option<Option<u64>> {
        self.store.size(file)
    }

    /// `wp_delete_file_from_directory()` of each file within its folder:
    /// deleted when both resolve inside the uploads folder, the file
    /// below the folder.
    pub(crate) fn delete(&self, files: &[(Vec<u8>, Vec<u8>)]) {
        self.store.delete(files);
    }

    /// Where the files are, for what serves them.
    pub(crate) fn place(&self) -> &Place {
        &self.place
    }

    /// Where a bucket keeps the uploads, for Media Settings; none for the
    /// uploads folder.
    pub(crate) fn note(&self) -> Option<hyscribe_admin::settings::StorageNote> {
        match &self.place {
            Place::Bucket(remote) => Some(hyscribe_admin::settings::StorageNote {
                location: String::from_utf8_lossy(&self.basedir()).into_owned(),
                public_url: remote.public(),
            }),
            Place::Folder(_) => None,
        }
    }

    /// The URL below which the bucket's uploads are fetched when visitors
    /// fetch them from it, the address the site gives its uploads.
    pub fn public_url(&self) -> Option<Vec<u8>> {
        match &self.place {
            Place::Bucket(remote) => remote.public().map(String::into_bytes),
            Place::Folder(_) => None,
        }
    }

    /// The uploads with `hooks` attached, as a test attaches them until
    /// the extension runtime does.
    #[cfg(test)]
    pub(crate) fn with_hooks(self, hooks: Arc<dyn UploadHooks>) -> Uploads {
        Uploads { hooks, ..self }
    }
}

/// An uploaded file as `$_FILES` describes it.
#[derive(Clone, Debug)]
pub struct Sent {
    /// `name`, as sent.
    pub name: Vec<u8>,
    /// `type`, as sent.
    pub kind: Vec<u8>,
    /// `error`: why the file did not arrive, as its message.
    pub error: Option<String>,
    /// The file's bytes.
    pub bytes: Bytes,
}

impl Sent {
    /// The file `name` of `kind` with `bytes`, as PHP takes it: no file
    /// without a name, and none over `max` bytes, as over
    /// `upload_max_filesize`.
    pub(crate) fn new(name: Vec<u8>, kind: Vec<u8>, bytes: Bytes, max: u64) -> Sent {
        let error = match name.is_empty() {
            true => Some(NO_FILE),
            false => (bytes.len() as u64 > max).then_some(TOO_LARGE),
        };
        Sent {
            name,
            kind,
            bytes: if error.is_some() { Bytes::new() } else { bytes },
            error: error.map(String::from),
        }
    }
}

/// What `_wp_handle_upload()` gives: the file written, its URL and type.
#[derive(Clone, Debug)]
pub struct Handled {
    /// `file`: its path within the uploads folder.
    pub file: String,
    /// `url`.
    pub url: Vec<u8>,
    /// `type`.
    pub mime: String,
    /// The name the file was sent as, with the extension its type gives.
    pub name: Vec<u8>,
    /// The file's bytes.
    pub bytes: Bytes,
}

/// Why an upload stops.
#[derive(Debug, PartialEq)]
pub(crate) enum Refused {
    /// The error message PHP gives.
    Message(String),
    /// What is not ported: 501, before anything is written.
    Unported,
    /// A write or file that failed, the error page's text.
    Failed(String),
    /// An insert `wpdb` refused for text that is not valid UTF-8, with its
    /// `$last_error`: PHP leaves the file it wrote.
    Invalid(String),
}

impl From<hyscribe_write::Error> for Refused {
    fn from(err: hyscribe_write::Error) -> Refused {
        match err {
            hyscribe_write::Error::Unported(_) | hyscribe_write::Error::Refused(_) => {
                Refused::Unported
            }
            hyscribe_write::Error::InvalidText(last_error) => Refused::Invalid(last_error),
            err => Refused::Failed(format!("{err:?}")),
        }
    }
}

/// Why a file was not written, with the folder as PHP shows it.
enum Unwritten {
    /// The folder could not be made.
    Folder(String),
    /// The file could not be written.
    File(String),
}

/// Who uploads: what the type check allows them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Who {
    /// `current_user_can( 'unfiltered_html' )`.
    pub unfiltered_html: bool,
    /// `current_user_can( 'unfiltered_upload' )`.
    pub unfiltered_upload: bool,
}

/// Whether a request is one that takes an upload: hs-admin's upload
/// screens, and the REST API's media collection.
pub(crate) fn takes_upload(uri: &axum::http::Uri) -> bool {
    let path = uri.path();
    let route = hyscribe_phpser::parse_str(uri.query().unwrap_or_default().as_bytes());
    let route = route.get_str("rest_route").and_then(Value::as_bytes);
    ["/hs-admin/async-upload", "/hs-admin/media-new"].contains(&path)
        || path.ends_with("/wp-json/wp/v2/media")
        || route == Some(b"/wp/v2/media")
}

/// `$_FILES`: each file sent, by its field.
pub(crate) type Files = Vec<(Vec<u8>, Sent)>;

/// `$_POST` and `$_FILES` of a `multipart/form-data` body, by field, a
/// file over `max` bytes refused as PHP refuses one over
/// `upload_max_filesize`; `None` for another body, or one it cannot read.
pub(crate) fn form(
    headers: &axum::http::HeaderMap,
    body: &Bytes,
    max: u64,
) -> Option<(Value, Files)> {
    let kind = headers.get(axum::http::header::CONTENT_TYPE)?.as_bytes();
    let form = crate::multipart::read(body, crate::multipart::boundary(kind)?)?;
    let files = form.files.iter().map(|file| {
        let (name, kind) = (file.name.clone(), file.kind.clone());
        let sent = Sent::new(name, kind, body.slice_ref(file.bytes), max);
        (file.field.clone(), sent)
    });
    Some((form.post(), files.collect()))
}

/// The first bytes read of an image to find its size, then sixteen times more.
const HEADER_BYTES: u64 = 64 << 10;

/// The folder of the personal data export files, which hold what a person
/// asked for and never leave the machine.
pub(crate) const EXPORTS: &str = "wp-personal-data-exports";

/// Whether `relative` is in the folder of the personal data exports.
pub(crate) fn private(relative: &str) -> bool {
    relative.split('/').next() == Some(EXPORTS)
}

/// A file name that stays in its folder: not empty, no separator or NUL,
/// and no leading dot, so never `.`, `..` or a temporary file.
pub(crate) fn stays(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && portable(name)
}

/// Every file name is one on Unix.
#[cfg(unix)]
fn portable(_name: &str) -> bool {
    true
}

/// A file name Windows keeps as one: no drive or stream colon, no trailing
/// dot or space (which Windows drops), and no device name (`CON`, `NUL`,
/// `COM1`, `LPT1` and so on, with an extension too).
#[cfg(windows)]
fn portable(name: &str) -> bool {
    const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|device| {
        stem.strip_prefix(device)
            .is_some_and(|n| n.len() == 1 && n.bytes().all(|b| b.is_ascii_digit()))
    });
    !name.contains(':')
        && !name.ends_with(['.', ' '])
        && !DEVICES.contains(&stem.as_str())
        && !numbered
}

/// `file`, an attachment's path in the database, as a path.
#[cfg(unix)]
fn relative(file: &[u8]) -> Option<&Path> {
    use std::os::unix::ffi::OsStrExt as _;
    Some(Path::new(std::ffi::OsStr::from_bytes(file)))
}

/// `file` as a path on Windows: UTF-8, each name one Windows keeps.
#[cfg(windows)]
fn relative(file: &[u8]) -> Option<&Path> {
    let text = std::str::from_utf8(file).ok()?;
    let mut names = text.split(['/', '\\']).filter(|name| !name.is_empty());
    names.all(portable).then(|| Path::new(text))
}

/// File names (not paths) directly in `folder`, lossy UTF-8; one unreadable entry fails the listing.
fn names(folder: &Path) -> std::io::Result<Vec<String>> {
    std::fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect()
}

/// `folder/name` with `bytes`, written under a temporary name first: linked
/// to a name not taken, or renamed over one with `replace`.
fn place(folder: &Path, name: &str, bytes: &[u8], replace: bool) -> std::io::Result<()> {
    static TEMPORARY: AtomicU64 = AtomicU64::new(0);
    if !stays(name) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let n = TEMPORARY.fetch_add(1, Ordering::Relaxed);
    let temporary = folder.join(format!(".hyscribe-upload-{}-{n}", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.write(true).create_new(true).open(&temporary)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| folder_mode(folder, &file))
        .and_then(|()| file.sync_all());
    let placed = written.and_then(|()| match replace {
        true => std::fs::rename(&temporary, folder.join(name)),
        false => std::fs::hard_link(&temporary, folder.join(name)),
    });
    // Renamed, the temporary name is gone already.
    let _ = std::fs::remove_file(&temporary);
    placed
}

/// `_wp_handle_upload()`'s mode for a file of `folder`: the folder's own
/// without execute bits, whatever the umask.
#[cfg(unix)]
fn folder_mode(folder: &Path, file: &std::fs::File) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(folder).map(|meta| meta.permissions().mode() & 0o666);
    mode.and_then(|mode| file.set_permissions(std::fs::Permissions::from_mode(mode)))
}

/// Windows keeps the folder's permissions.
#[cfg(not(unix))]
fn folder_mode(_: &Path, _: &std::fs::File) -> std::io::Result<()> {
    Ok(())
}

/// `wp_upload_dir()`'s folder for `subdir`, made if missing: `None` when
/// it cannot be made or leads outside `base`. Only `base` and the folders
/// above it are followed when they are links: a `..`, a root or a name the
/// system cannot keep in `subdir` is refused before anything is made, and
/// so is a link or a file in place of any folder below `base`.
pub(crate) fn folder(base: &Path, subdir: &str) -> Option<PathBuf> {
    let anchor = base.ancestors().find(|path| path.is_dir())?;
    let below = base.strip_prefix(anchor).unwrap_or(base);
    let subdir: Vec<&str> = subdir
        .split(['/', '\\'])
        .filter(|part| !matches!(*part, "" | "."))
        .collect();
    let parts: Vec<&OsStr> = below.iter().chain(subdir.iter().map(OsStr::new)).collect();
    let named = |part: &&OsStr| {
        let components = Path::new(part).components().collect::<Vec<_>>();
        matches!(components[..], [Component::Normal(_)])
    };
    if !(parts.iter().all(named) && subdir.iter().all(|part| portable(part))) {
        return None;
    }
    #[cfg(unix)]
    let made = walk(anchor, &parts).ok()?;
    #[cfg(not(unix))]
    let made = make_checked(anchor, &parts).ok()?;
    match (made.canonicalize(), base.canonicalize()) {
        (Ok(made), Ok(base)) if made.starts_with(&base) => Some(made),
        _ => None,
    }
}

/// `anchor/parts...`, each folder of `parts` made if missing and opened
/// from the one above it without following a link.
#[cfg(unix)]
fn walk(anchor: &Path, parts: &[&OsStr]) -> rustix::io::Result<PathBuf> {
    let start = rustix::fs::open(anchor, FOLDER, rustix::fs::Mode::empty());
    let walk = |start| parts.iter().try_fold((start, anchor.to_path_buf()), step);
    start.and_then(walk).map(|(_, path)| path)
}

/// Flags that open a folder, and nothing else.
#[cfg(unix)]
const FOLDER: rustix::fs::OFlags = rustix::fs::OFlags::RDONLY
    .union(rustix::fs::OFlags::DIRECTORY)
    .union(rustix::fs::OFlags::CLOEXEC);

/// Flags that open a folder that is not a link.
#[cfg(unix)]
const NOT_A_LINK: rustix::fs::OFlags = FOLDER.union(rustix::fs::OFlags::NOFOLLOW);

/// The folder `part` of the open folder `dir` at `path`, made if missing,
/// opened only if it is a folder and not a link. As `wp_mkdir_p()` does, a
/// folder made takes the mode of the folder above it, whatever the umask:
/// it is made with that mode, never wider, then set to it.
#[cfg(unix)]
fn step(
    (dir, path): (std::os::fd::OwnedFd, PathBuf),
    part: &&OsStr,
) -> rustix::io::Result<(std::os::fd::OwnedFd, PathBuf)> {
    use rustix::fs::{Mode, fchmod, fstat, mkdirat, openat};
    let path = path.join(part);
    #[cfg(test)]
    tests::before_making(&path);
    let made = fstat(&dir).and_then(|stat| {
        let mode = Mode::from_raw_mode(stat.st_mode);
        mkdirat(&dir, *part, mode).map(|()| mode)
    });
    let next = openat(&dir, *part, NOT_A_LINK, Mode::empty())?;
    match made {
        Ok(mode) => fchmod(&next, mode).map(|()| (next, path)),
        Err(_) => Ok((next, path)),
    }
}

/// `anchor/parts...`, made if missing once the deepest folder there already
/// is lies inside `anchor`, links followed: Windows's way, where the
/// folders keep the permissions Windows gives them. Unix tests it too.
#[cfg(any(test, not(unix)))]
fn make_checked(anchor: &Path, parts: &[&OsStr]) -> std::io::Result<PathBuf> {
    let folder = parts
        .iter()
        .fold(anchor.to_path_buf(), |path, part| path.join(part));
    let deepest = folder.ancestors().find(|path| path.is_dir());
    match (deepest.map(Path::canonicalize), anchor.canonicalize()) {
        (Some(Ok(deepest)), Ok(anchor)) if deepest.starts_with(&anchor) => {
            std::fs::create_dir_all(&folder).map(|()| folder)
        }
        _ => Err(std::io::ErrorKind::PermissionDenied.into()),
    }
}

impl Uploads {
    /// `_wp_handle_upload( $file, $overrides, $time )` of `sent` by `who`
    /// for a post dated `time` (`current_time( 'mysql' )` without one):
    /// the file written, once its prefilter, error, size and type pass.
    pub(crate) fn handle(
        &self,
        site: &Site,
        sent: Sent,
        (time, who): (&str, Who),
        sideload: bool,
    ) -> Result<Handled, Refused> {
        let sent = match sideload {
            true => self.hooks.wp_handle_sideload_prefilter(sent),
            false => self.hooks.wp_handle_upload_prefilter(sent),
        };
        if let Some(error) = sent.error {
            return Err(Refused::Message(error));
        }
        if sent.bytes.is_empty() {
            return Err(Refused::Message(EMPTY.into()));
        }
        let name = String::from_utf8_lossy(&sent.name).into_owned();
        let checked = wp_check_filetype_and_ext(&sent.bytes, &name, who.unfiltered_html)
            .map_err(|_| Refused::Unported)?;
        let name = checked
            .proper_filename
            .map_or(sent.name, String::into_bytes);
        let (_, mime) = match checked.ext_type {
            Some(found) => found,
            // A type PHP lets through by the browser's word alone.
            None if who.unfiltered_upload => return Err(Refused::Unported),
            None => return Err(Refused::Message(NOT_ALLOWED.into())),
        };
        // Only the default folder and URL are ported.
        // A bucket keeps the files where its prefix says, whatever the options.
        let option = |name: &str| site.raw_option(name);
        let path = hyscribe_phpser::php_trim(option("upload_path"));
        let default = is_empty_string(path) || path == b"wp-content/uploads";
        let folder = matches!(self.place, Place::Folder(_));
        if folder && (!default || !is_empty_string(option("upload_url_path"))) {
            return Err(Refused::Unported);
        }
        let (file, url) = match self.write_file(site, time, &name, &sent.bytes, who) {
            Ok(written) => written,
            Err(Unwritten::Folder(shown)) => {
                return Err(Refused::Message(format!(
                    "Unable to create directory {shown}. Is its parent directory writable by the server?"
                )));
            }
            Err(Unwritten::File(shown)) => {
                return Err(Refused::Message(format!(
                    "The uploaded file could not be moved to {shown}."
                )));
            }
        };
        let handled = Handled {
            url,
            file: file.clone(),
            mime: mime.into(),
            name,
            bytes: sent.bytes,
        };
        let context = if sideload { "sideload" } else { "upload" };
        let filtered = self.hooks.wp_handle_upload(handled, context);
        Ok(Handled { file, ..filtered })
    }

    /// `bytes` written as `name`, numbered past the files of the uploads
    /// folder of the month `time` (`wp_upload_dir( $time )`), made if
    /// missing: the file's path within the uploads folder and its URL.
    fn write_file(
        &self,
        site: &Site,
        time: &str,
        name: &[u8],
        bytes: &[u8],
        who: Who,
    ) -> Result<(String, Vec<u8>), Unwritten> {
        let subdir = match is_empty_string(site.raw_option("uploads_use_yearmonth_folders")) {
            true => String::new(),
            false => {
                let part = |range| time.get(range).unwrap_or_default();
                format!("/{}/{}", part(0..4), part(5..7))
            }
        };
        let shown = format!("wp-content/uploads{subdir}");
        let mut files = self
            .store
            .names(&subdir)
            .map_err(|fault| fault.at(shown.clone()))?;
        // A name another upload took since the listing is numbered past.
        let mut tries = 0;
        let unique = loop {
            let unique = wp_unique_filename(name, &files, who.unfiltered_html);
            match self.store.put(&subdir, &unique, bytes, false) {
                Ok(()) => break unique,
                Err(Fault::Taken) if tries < TAKEN_TRIES => {
                    tries += 1;
                    files.push(unique);
                }
                Err(fault) => return Err(fault.at(shown)),
            }
        };
        let base =
            hyscribe_render::attachment::upload_baseurl(&|name| site.raw_option(name).to_vec());
        let file = format!("{}/{unique}", subdir.trim_start_matches('/'));
        let file = file.trim_start_matches('/').to_string();
        Ok((file.clone(), [&base[..], b"/", file.as_bytes()].concat()))
    }

    /// `wp_upload_bits( $name, null, $bits )` of a picture of `mime`, at
    /// `time`: the file written, `None` where PHP gives an error.
    pub(crate) fn upload_bits(
        &self,
        site: &Site,
        (name, mime): (&str, &[u8]),
        bits: &Bytes,
        time: &str,
    ) -> Option<Handled> {
        if self.hooks.wp_upload_bits(name, bits).is_some() {
            return None;
        }
        let nobody = Who {
            unfiltered_html: false,
            unfiltered_upload: false,
        };
        let (file, url) = self
            .write_file(site, time, name.as_bytes(), bits, nobody)
            .ok()?;
        Some(Handled {
            file,
            url,
            mime: String::from_utf8_lossy(mime).into_owned(),
            name: name.as_bytes().to_vec(),
            bytes: bits.clone(),
        })
    }

    /// Deletes an upload `handle()` wrote, when what follows stops it.
    pub(crate) fn discard(&self, handled: &Handled) {
        self.store.remove(&handled.file);
    }

    /// `wp_generate_attachment_metadata( $id, $file )` of the attachment
    /// `id`, made on a worker, its files written beside the upload.
    pub(crate) fn generate(
        &self,
        site: &Site,
        handled: &Handled,
        id: u64,
    ) -> Result<Generated, Refused> {
        let sizes = hyscribe_image::subsizes::wp_get_registered_image_subsizes(&|name| {
            site.raw_option(name).to_vec()
        });
        let host = hyscribe_render::link::host(site.raw_option("siteurl"));
        let (bytes, file, mime) = (
            handled.bytes.clone(),
            handled.file.clone(),
            handled.mime.clone(),
        );
        let (limits, hooks) = (self.limits, Arc::clone(&self.hooks));
        let generated = self.pool.run(move || {
            let upload = Upload {
                bytes: &bytes,
                file: &file,
                attachment: id,
            };
            let hooks: &dyn Hooks = &*hooks;
            wp_generate_attachment_metadata(upload, &mime, sizes, &limits, hooks, &host)
        });
        // A job the pool drops, or metadata not ported, which the routes
        // read before the insert, leaves the attachment without metadata.
        let Some(Ok(mut generated)) = generated else {
            return Err(Refused::Failed("no metadata was made".into()));
        };
        let subdir = handled
            .file
            .rsplit_once('/')
            .map_or("", |(subdir, _)| subdir);
        let attached = generated.attached_file.as_deref().unwrap_or(&handled.file);
        let attached = attached.rsplit('/').next().unwrap_or_default().to_string();
        let mut left_out = Vec::new();
        for saved in &generated.files {
            let name = saved.path.rsplit('/').next().unwrap_or_default();
            if self.store.put(subdir, name, &saved.bytes, true).is_ok() {
                continue;
            }
            // The row names the original, which stays, as PHP keeps it when
            // a size cannot be written. A bucket leaves the size out of the
            // metadata; the folder stops, as it always has.
            if matches!(self.place, Place::Folder(_)) || name == attached {
                return Err(Refused::Failed("a size was not written".into()));
            }
            eprintln!("uploads: the size {name} was not put in the bucket and is left out");
            left_out.push(name.to_string());
        }
        for name in &left_out {
            generated
                .files
                .retain(|saved| !saved.path.ends_with(name.as_str()));
            leave_out(&mut generated.meta, name);
        }
        Ok(generated)
    }

    /// `wp_getimagesize()` of the file `file` within the uploads folder,
    /// read up to the image byte limit: `None` for a file that is missing,
    /// unreadable or not an image.
    pub(crate) fn image_size(&self, file: &str) -> Option<(u32, u32)> {
        // A header is in the first bytes: a bucket is asked for a small
        // prefix, and for more only while the header needs it.
        let mut asked = HEADER_BYTES;
        loop {
            let take = asked.min(self.limits.bytes);
            let bytes = self.store.read(file, take)?;
            if let Some(size) = hyscribe_image::header::getimagesize(&bytes) {
                return Some((size.width, size.height));
            }
            if (bytes.len() as u64) < take || take >= self.limits.bytes {
                return None;
            }
            asked = asked.saturating_mul(16);
        }
    }

    /// `add_attachment`, once the attachment's action is committed.
    pub(crate) fn added(&self, id: u64) {
        self.hooks.add_attachment(id);
    }
}

/// `meta` without the size whose file is `name`.
fn leave_out(meta: &mut Value, name: &str) {
    let Value::Array(entries) = meta else {
        return;
    };
    for (key, sizes) in entries.iter_mut() {
        let (Key::String(key), Value::Array(sizes)) = (&*key, sizes) else {
            continue;
        };
        if key != b"sizes" {
            continue;
        }
        sizes.retain(|(_, size)| {
            let Value::Array(fields) = size else {
                return true;
            };
            !fields.iter().any(|(field, value)| {
                matches!((field, value), (Key::String(f), Value::String(v)) if f == b"file" && v == name.as_bytes())
            })
        });
    }
}

#[cfg(test)]
pub(crate) mod tests;
