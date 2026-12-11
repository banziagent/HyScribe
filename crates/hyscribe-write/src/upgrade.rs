// SPDX-License-Identifier: AGPL-3.0-or-later

//! The database upgrade WordPress 7.2 runs for a site on 7.0 or 7.1:
//! `wp_upgrade()` and `upgrade_all()` of `wp-admin/includes/upgrade.php`
//! (ADR 0003's 2026-12-11 amendment). Every release since 7.0 has
//! `db_version` 61833, so the only steps left to run are `populate_options()`
//! (the options 7.2 added, the unused ones deleted), the two `maybe_disable_*`
//! checks and the version. The schema is unchanged: HyScribe never runs
//! `dbDelta()` over core's tables. Each function runs inside the caller's
//! [`Write`], which the caller commits.

use hyscribe_db::{DB_VERSION, Write};
use hyscribe_phpser::{Key, Value};

use crate::Error;
use crate::actions::do_action;
use crate::options::{delete_option, delete_transient, get_option, stored_bytes, update_option};

/// `MONTH_IN_SECONDS`, as `admin_email_lifespan` counts six of them.
const MONTH: i64 = 30 * 86_400;

/// Options that `populate_options()` keeps out of the autoloaded set.
const FAT_OPTIONS: [&str; 5] = [
    "moderation_keys",
    "recently_edited",
    "disallowed_keys",
    "uninstall_plugins",
    "auto_plugin_theme_update_emails",
];

/// What the options of `populate_options()` answer from the site, not the
/// release.
#[derive(Debug, Clone)]
pub struct Site<'a> {
    /// `wp_guess_url()`, the default `siteurl` and `home`.
    pub url: &'a str,
    /// The core default theme, the default `template` and `stylesheet`.
    pub theme: &'a str,
    /// The time of the upgrade.
    pub now: i64,
}

/// A default option's value: PHP's integer or string, or an empty array.
enum Default {
    Int(i64),
    Text(String),
    Empty,
}

use Default::{Empty, Int};

fn text(value: &str) -> Default {
    Default::Text(value.into())
}

/// `populate_options()`'s `$defaults` of WordPress 7.2, in its order, with
/// the old database version `old` that `initial_db_version` records.
fn defaults(site: &Site<'_>, old: i64) -> Vec<(&'static str, Default)> {
    let mut all = vec![
        ("siteurl", text(site.url)),
        ("home", text(site.url)),
        ("blogname", text("My Site")),
        ("blogdescription", text("")),
        ("users_can_register", Int(0)),
        ("admin_email", text("you@example.com")),
        ("start_of_week", text("1")),
        ("use_balanceTags", Int(0)),
        ("use_smilies", Int(1)),
        ("require_name_email", Int(1)),
        ("comments_notify", Int(1)),
        ("posts_per_rss", Int(10)),
        ("rss_use_excerpt", Int(0)),
        ("mailserver_url", text("mail.example.com")),
        ("mailserver_login", text("login@example.com")),
        ("mailserver_pass", text("")),
        ("mailserver_port", Int(110)),
        ("default_category", Int(1)),
        ("default_comment_status", text("open")),
        ("default_ping_status", text("open")),
        ("default_pingback_flag", Int(1)),
        ("posts_per_page", Int(10)),
        ("date_format", text("F j, Y")),
        ("time_format", text("g:i a")),
        ("links_updated_date_format", text("F j, Y g:i a")),
        ("comment_moderation", Int(0)),
        ("moderation_notify", Int(1)),
        ("permalink_structure", text("")),
        ("rewrite_rules", text("")),
        ("hack_file", Int(0)),
        ("blog_charset", text("UTF-8")),
        ("moderation_keys", text("")),
        ("active_plugins", Empty),
        ("category_base", text("")),
        ("ping_sites", text("https://rpc.pingomatic.com/")),
        ("comment_max_links", Int(2)),
        ("gmt_offset", Int(0)),
        ("default_email_category", Int(1)),
        ("recently_edited", text("")),
        ("template", text(site.theme)),
        ("stylesheet", text(site.theme)),
        ("comment_registration", Int(0)),
        ("html_type", text("text/html")),
        ("use_trackback", Int(0)),
        ("default_role", text("subscriber")),
        ("db_version", Int(DB_VERSION as i64)),
        ("uploads_use_yearmonth_folders", Int(1)),
        ("upload_path", text("")),
        ("blog_public", text("1")),
        ("default_link_category", Int(2)),
        ("show_on_front", text("posts")),
        ("tag_base", text("")),
        ("show_avatars", text("1")),
        ("avatar_rating", text("G")),
        ("upload_url_path", text("")),
        ("thumbnail_size_w", Int(150)),
        ("thumbnail_size_h", Int(150)),
        ("thumbnail_crop", Int(1)),
        ("medium_size_w", Int(300)),
        ("medium_size_h", Int(300)),
        ("avatar_default", text("mystery")),
        ("large_size_w", Int(1024)),
        ("large_size_h", Int(1024)),
        ("image_default_link_type", text("none")),
        ("image_default_size", text("")),
        ("image_default_align", text("")),
        ("close_comments_for_old_posts", Int(0)),
        ("close_comments_days_old", Int(14)),
        ("thread_comments", Int(1)),
        ("thread_comments_depth", Int(5)),
        ("page_comments", Int(0)),
        ("comments_per_page", Int(50)),
        ("default_comments_page", text("newest")),
        ("comment_order", text("asc")),
        ("sticky_posts", Empty),
        ("widget_categories", Empty),
        ("widget_text", Empty),
        ("widget_rss", Empty),
        ("uninstall_plugins", Empty),
        ("timezone_string", text("")),
        ("page_for_posts", Int(0)),
        ("page_on_front", Int(0)),
        ("default_post_format", Int(0)),
        ("link_manager_enabled", Int(0)),
        ("finished_splitting_shared_terms", Int(1)),
        ("site_icon", Int(0)),
        ("medium_large_size_w", Int(768)),
        ("medium_large_size_h", Int(0)),
        ("wp_page_for_privacy_policy", Int(0)),
        ("show_comments_cookies_opt_in", Int(1)),
        ("admin_email_lifespan", Int(site.now + 6 * MONTH)),
        ("disallowed_keys", text("")),
        ("comment_previously_approved", Int(1)),
        ("auto_plugin_theme_update_emails", Empty),
        ("auto_update_core_dev", text("enabled")),
        ("auto_update_core_minor", text("enabled")),
        ("auto_update_core_major", text("enabled")),
        ("wp_force_deactivated_plugins", Empty),
        ("wp_attachment_pages_enabled", Int(0)),
        ("wp_notes_notify", Int(1)),
        ("wp_random_base", text("")),
    ];
    let initial = if old != 0 && old < DB_VERSION as i64 {
        old
    } else {
        DB_VERSION as i64
    };
    all.push(("initial_db_version", Int(initial)));
    all
}

/// The options `populate_options()` deletes as unused, `can_compress_scripts`
/// among them from 7.2 on (the compression test is gone).
const UNUSED: &[&str] = &[
    "blodotgsping_url",
    "bodyterminator",
    "emailtestonly",
    "phoneemail_separator",
    "smilies_directory",
    "subjectprefix",
    "use_bbcode",
    "use_blodotgsping",
    "use_phoneemail",
    "use_quicktags",
    "use_weblogsping",
    "weblogs_cache_file",
    "use_preview",
    "use_htmltrans",
    "fileupload_allowedusers",
    "default_post_status",
    "default_post_category",
    "archive_mode",
    "time_difference",
    "links_minadminlevel",
    "links_use_adminlevels",
    "links_rating_type",
    "links_rating_char",
    "links_rating_ignore_zero",
    "links_rating_single_image",
    "links_rating_image0",
    "links_rating_image1",
    "links_rating_image2",
    "links_rating_image3",
    "links_rating_image4",
    "links_rating_image5",
    "links_rating_image6",
    "links_rating_image7",
    "links_rating_image8",
    "links_rating_image9",
    "links_recently_updated_time",
    "links_recently_updated_prepend",
    "links_recently_updated_append",
    "weblogs_cacheminutes",
    "comment_allowed_tags",
    "search_engine_friendly_urls",
    "default_geourl_lat",
    "default_geourl_lon",
    "use_default_geourl",
    "weblogs_xml_url",
    "new_users_can_blog",
    "_wpnonce",
    "_wp_http_referer",
    "Update",
    "action",
    "rich_editing",
    "autosave_interval",
    "deactivated_plugins",
    "can_compress_scripts",
    "page_uris",
    "update_core",
    "update_plugins",
    "update_themes",
    "doing_cron",
    "random_seed",
    "rss_excerpt_length",
    "secret",
    "use_linksupdate",
    "default_comment_status_page",
    "wporg_popular_tags",
    "what_to_show",
    "rss_language",
    "language",
    "enable_xmlrpc",
    "enable_app",
    "embed_autourls",
    "default_post_edit_rows",
    "gzipcompression",
    "advanced_edit",
];

/// `populate_options()`: inserts the default options the site lacks in one
/// statement, then deletes the unused options, the magpie caches and the
/// expired transients. `old` is the site's `db_version` before the upgrade.
pub async fn populate_options(
    write: &mut Write<'_>,
    site: &Site<'_>,
    old: i64,
) -> Result<(), Error> {
    do_action(write, "populate_options", Vec::new());
    let defaults = defaults(site, old);
    let names: Vec<&str> = defaults.iter().map(|(name, _)| *name).collect();
    let existing = write.existing_options(&names).await?;
    let missing: Vec<(&str, Vec<u8>, &str)> = defaults
        .iter()
        .filter(|(name, _)| !existing.iter().any(|have| have == name))
        .map(|(name, value)| {
            let value = match value {
                Int(number) => Value::String(number.to_string().into_bytes()),
                Default::Text(text) => Value::String(text.clone().into_bytes()),
                Empty => Value::Array(Vec::<(Key, Value)>::new()),
            };
            let autoload = if FAT_OPTIONS.contains(name) {
                "off"
            } else {
                "on"
            };
            (*name, stored_bytes(&value), autoload)
        })
        .collect();
    write.insert_options(&missing).await?;
    // In case it is set, but blank, update "home".
    if get_option(write, "home").await?.is_empty() {
        update_option(
            write,
            "home",
            &Value::String(site.url.as_bytes().to_vec()),
            None,
        )
        .await?;
    }
    for name in write.existing_options(UNUSED).await? {
        delete_option(write, &name).await?;
    }
    write.delete_magpie_options().await?;
    write.delete_expired_transients(site.now).await?;
    Ok(())
}

/// `maybe_disable_link_manager()`: with no links left, the manager is off.
async fn maybe_disable_link_manager(write: &mut Write<'_>, old: i64) -> Result<(), Error> {
    let enabled = get_option(write, "link_manager_enabled").await?;
    if old >= 22006 && !enabled.is_empty() && !write.has_links().await? {
        update_option(write, "link_manager_enabled", &Value::Int(0), None).await?;
    }
    Ok(())
}

/// `maybe_disable_automattic_widgets()`: the plugin merged into core is
/// taken out of the active plugins.
async fn maybe_disable_automattic_widgets(write: &mut Write<'_>) -> Result<(), Error> {
    let Value::Array(mut plugins) = get_option(write, "active_plugins").await? else {
        return Ok(());
    };
    let is_widgets = |value: &Value| {
        let name = value.to_php_string();
        name.rsplit(|b| *b == b'/').next() == Some(b"widgets.php")
    };
    let Some(at) = plugins.iter().position(|(_, value)| is_widgets(value)) else {
        return Ok(());
    };
    plugins.remove(at);
    // `array_splice()` renumbers the list.
    let list = plugins
        .into_iter()
        .zip(0..)
        .map(|((_, value), at)| (Key::Int(at), value))
        .collect();
    update_option(write, "active_plugins", &Value::Array(list), None).await?;
    Ok(())
}

/// What `wp_upgrade()` did: the version the site had.
#[derive(Debug, PartialEq, Eq)]
pub enum Upgraded {
    /// The database was already at 7.2's version.
    Current,
    /// The database was upgraded from this `db_version`.
    From(i64),
}

/// [`wp_upgrade`] for the site as it is: its address from the options, the
/// release's default theme, and the time `now`.
pub async fn upgrade(write: &mut Write<'_>, now: i64) -> Result<Upgraded, Error> {
    let url = get_option(write, "siteurl").await?.to_php_string();
    let url = String::from_utf8_lossy(&url).into_owned();
    let site = Site {
        url: &url,
        theme: hyscribe_render::theme::DEFAULT,
        now,
    };
    wp_upgrade(write, &site).await
}

/// `wp_upgrade()` and `upgrade_all()`: nothing for a site at 7.2's
/// `db_version`; otherwise the options of 7.2, the version and `db_upgraded`,
/// the core block CSS transient deleted, and the `wp_upgrade` action.
pub async fn wp_upgrade(write: &mut Write<'_>, site: &Site<'_>) -> Result<Upgraded, Error> {
    let old = get_option(write, "db_version").await?.to_int();
    if old == DB_VERSION as i64 {
        return Ok(Upgraded::Current);
    }
    populate_options(write, site, old).await?;
    maybe_disable_link_manager(write, old).await?;
    maybe_disable_automattic_widgets(write).await?;
    let version = Value::Int(DB_VERSION as i64);
    update_option(write, "db_version", &version, None).await?;
    update_option(write, "db_upgraded", &Value::Bool(true), None).await?;
    delete_transient(write, "wp_core_block_css_files").await?;
    do_action(write, "wp_upgrade", vec![version, Value::Int(old)]);
    Ok(Upgraded::From(old))
}

#[cfg(test)]
mod tests;
