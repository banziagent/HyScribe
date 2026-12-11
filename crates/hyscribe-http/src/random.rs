// SPDX-License-Identifier: AGPL-3.0-or-later

//! Random content redirects (`WP::handle_random()` and `query.php`'s
//! `wp_random_content_*()`): a request for the home page or an archive that
//! carries the `random` query var, such as `/random/` or
//! `/random/category/news/`, is sent to a randomly chosen published post of
//! it, or is a 404 when there is none; a search with `random` is sent to the
//! search without it.

use std::collections::HashMap;
use std::sync::Arc;

use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::response::IntoResponse;
use hyscribe_db::DbError;
use hyscribe_model::{OrderBy, Post, PostQuery};
use hyscribe_phpser::{Key, Value, add_query_values, is_empty_string, parse_str, urlencode};

use crate::{
    Outcome, Site, author_alone, home_path, login, lossy, main_query, not_found, page_by_path,
    page_path, random_enabled, redirect, redirect_by, rewrite,
};

/// The most post IDs a lookup tries at once.
const SAMPLE: u64 = 50;

/// How many times a lookup of other IDs is made before every eligible post
/// is read.
const ATTEMPTS: usize = 3;

/// What `handle_random()` makes of a request: `None` when it is not one
/// for random content and goes on as any other.
pub(crate) async fn request(
    site: &Arc<Site>,
    original: &Uri,
    query: &HashMap<String, String>,
    read: bool,
) -> Result<Option<Outcome>, DbError> {
    if !query.contains_key("random") || !random_enabled() {
        return Ok(None);
    }
    // PHP's `empty()`.
    let set = |name: &str| {
        query
            .get(name)
            .is_some_and(|value| !is_empty_string(value.as_bytes()))
    };
    // Requests that are not for posts ignore `random`.
    if ["robots", "favicon", "sitemap", "feed", "tb"]
        .iter()
        .any(|name| set(name))
    {
        return Ok(None);
    }
    if query.contains_key("s") {
        return search(site, original, query, read).await;
    }
    if !read || !is_home_or_archive(site, query, set).await? {
        return Ok(None);
    }
    // Author archives are served only where `AUTHOR_ARCHIVES` allows them,
    // and with no query var of another kind.
    let authors = query.contains_key("author") || query.contains_key("author_name");
    if authors && (!site.author_archives || query.keys().any(|name| !author_alone(name))) {
        return Ok(Some(Outcome::Page(Box::new(not_found(site, false)))));
    }
    // `wp_get_random_content_post_types()`: posts, the one randomable type
    // there is, unless an attachment is asked for.
    if query.get("post_type").map(String::as_str) == Some("attachment") {
        return unrandomable(site, original).await;
    }
    let (found, _) = main_query(site, query, false).await?;
    let post = select(site, found).await?;
    Ok(Some(match post {
        Some(post) => redirect_to(site, &post).await,
        // An empty archive has no post to go to.
        None => Outcome::Page(Box::new(not_found(site, false))),
    }))
}

/// A request for random content of post types that cannot be: a 404 when
/// a rewrite rule asked for it, as `/random/` does, else the archive as it
/// would be without `random`.
async fn unrandomable(site: &Arc<Site>, original: &Uri) -> Result<Option<Outcome>, DbError> {
    let parsed = matched(site, original).await?;
    Ok(parsed
        .vars
        .iter()
        .any(|(name, _)| name == "random")
        .then(|| Outcome::Page(Box::new(not_found(site, false)))))
}

/// The rule the path of `original` matches, as `WP::parse_request()` finds it.
async fn matched(site: &Arc<Site>, original: &Uri) -> Result<rewrite::Parsed, DbError> {
    let home = home_path(&site.home);
    rewrite::parse_request(site, &site.rewriter, home, original.path()).await
}

/// `WP_Query::$is_random`'s condition on the kind of request: the blog
/// home or an archive, none of a post, page, attachment or the 404 page.
async fn is_home_or_archive(
    site: &Site,
    query: &HashMap<String, String>,
    set: impl Fn(&str) -> bool,
) -> Result<bool, DbError> {
    let singular = [
        "p",
        "name",
        "attachment",
        "attachment_id",
        "subpost",
        "subpost_id",
    ];
    if singular.iter().any(|name| set(name)) || crate::asks_404(query) {
        return Ok(false);
    }
    // A page is singular, but the page for posts is the blog.
    let Some(posts_page) = site.posts_page() else {
        return Ok(!set("page_id") && !set("pagename"));
    };
    let by_id = query.get("page_id").map_or(0, |id| crate::absint(id));
    if set("page_id") && by_id != posts_page {
        return Ok(false);
    }
    if set("pagename") {
        let parts = page_path(&query["pagename"]);
        let pages = site.db.named_pages(&parts).await?;
        return Ok(page_by_path(&parts, &pages).is_some_and(|page| page.id == posts_page));
    }
    Ok(true)
}

/// The post of the archive `query` makes that a random content request goes
/// to: published, with no password, among those of random post IDs.
async fn select(site: &Site, mut query: PostQuery) -> Result<Option<Post>, DbError> {
    query.post_types = vec!["post".into()];
    query.statuses = Vec::new();
    query.has_password = Some(false);
    query.logged_in = false;
    query.sticky = Vec::new();
    query.order = Vec::new();
    query.offset = 0;
    let max = site.db.max_post_id().await?;
    for _ in 0..ATTEMPTS {
        // The kernel's random source failing selects no post.
        let Some(ids) = sample_ids(max) else {
            return Ok(None);
        };
        let mut sampled = query.clone();
        // Among the IDs the archive already limits to, as `post__in` does.
        let wanted = match &query.include {
            Some(limit) => ids.into_iter().filter(|id| limit.contains(id)).collect(),
            None => ids,
        };
        sampled.include = Some(wanted);
        sampled.limit = u32::try_from(SAMPLE).unwrap_or(50);
        let found = site.db.posts(&sampled).await?;
        if let Some(post) = pick(found) {
            return Ok(Some(post));
        }
        // Every ID was in the sample: there is no other to try.
        if max <= SAMPLE {
            return Ok(None);
        }
    }
    // Eligible posts are sparse among the IDs: one of all of them.
    query.order = vec![(OrderBy::Random, false)];
    query.limit = 1;
    Ok(site.db.posts(&query).await?.into_iter().next())
}

/// `wp_get_random_content_sample_ids()`: every post ID up to `max` when
/// there are no more than 50, else 50 distinct IDs from 1 to `max`.
fn sample_ids(max: u64) -> Option<Vec<u64>> {
    if max <= SAMPLE {
        return Some((1..=max.max(1)).collect());
    }
    let mut ids = Vec::new();
    let top = i64::try_from(max).unwrap_or(i64::MAX);
    while ids.len() < usize::try_from(SAMPLE).unwrap_or(50) {
        let id = u64::try_from(hyscribe_auth::wp_rand(1, top).ok()?).unwrap_or(1);
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Some(ids)
}

/// One of `posts`, at random.
fn pick(mut posts: Vec<Post>) -> Option<Post> {
    let last = i64::try_from(posts.len().checked_sub(1)?).unwrap_or(0);
    let at = hyscribe_auth::wp_rand(0, last).ok()?;
    Some(posts.swap_remove(usize::try_from(at).unwrap_or(0)))
}

/// `wp_random_content_redirect()`: `get_permalink()` of the post, sent with
/// `nocache_headers()` and `X-Robots-Tag: noindex, follow`, as a 302.
async fn redirect_to(site: &Arc<Site>, post: &Post) -> Outcome {
    let location = site.permalink(post).await;
    let location = redirect::wp_sanitize_redirect(location.as_bytes());
    let mut response = StatusCode::FOUND.into_response();
    let headers = response.headers_mut();
    for (name, value) in login::nocache() {
        if let Ok(value) = HeaderValue::from_str(&value) {
            headers.insert(name, value);
        }
    }
    headers.insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, follow"),
    );
    if let Ok(location) = HeaderValue::from_bytes(&location) {
        headers.insert(header::LOCATION, location);
    }
    let (name, value) = redirect_by();
    if let Ok(value) = HeaderValue::from_str(&value) {
        headers.insert(name, value);
    }
    Outcome::Answered(response)
}

/// `WP::redirect_random_search()`: the search without `random`, as a 301,
/// when that is somewhere else than the request.
async fn search(
    site: &Arc<Site>,
    original: &Uri,
    query: &HashMap<String, String>,
    read: bool,
) -> Result<Option<Outcome>, DbError> {
    if !read {
        return Ok(None);
    }
    let links = site.permalinks();
    let parsed = matched(site, original).await?;
    let mut requested = String::new();
    if !parsed.request.is_empty() {
        // Bytes a redirect cannot carry are encoded, not decoded first.
        let mut path = String::new();
        for byte in parsed.request.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~+%/".contains(&byte) {
                path.push(char::from(byte));
            } else {
                path.push_str(&lossy(&urlencode_raw(byte)));
            }
        }
        requested = links.trailing(&path);
        let root = links.root();
        if !root.is_empty() && !requested.starts_with(root) {
            requested = format!("{root}{requested}");
        }
    }
    let get = parse_str(original.query().unwrap_or_default().as_bytes());
    let mut args = get.as_array().map(<[_]>::to_vec).unwrap_or_default();
    let mut path = requested.clone();
    if parsed.vars.iter().any(|(name, _)| name == "random") {
        // The path asks for random content, so it cannot be kept: what it
        // was rewritten to takes its place.
        path = String::new();
        for name in query_var_names(site, query) {
            let value = Value::String(query[&name].clone().into_bytes());
            let key = Key::from_php_string(name.into_bytes());
            match args.iter_mut().find(|(seen, _)| *seen == key) {
                Some(slot) => slot.1 = value,
                None => args.push((key, value)),
            }
        }
    }
    args.retain(|(name, _)| *name != Key::from_php_string(b"random".to_vec()));
    let home = |path: &str| format!("{}/{path}", site.home);
    let location = add_query_values(&encoded(&args), home(&path).as_bytes());
    let given = add_query_values(
        &encoded(get.as_array().unwrap_or_default()),
        home(&requested).as_bytes(),
    );
    // Nothing to remove: the request would be sent to itself.
    if given == location {
        return Ok(None);
    }
    let sent = redirect::wp_safe_redirect(site, &location, "");
    if sent.is_empty() {
        return Ok(None);
    }
    let response = (
        StatusCode::MOVED_PERMANENTLY,
        [(header::LOCATION, sent), redirect_by()],
    );
    Ok(Some(Outcome::Answered(response.into_response())))
}

/// `urlencode()` of one byte.
fn urlencode_raw(byte: u8) -> Vec<u8> {
    format!("%{byte:02X}").into_bytes()
}

/// The names of `WP::$query_vars` the request set, in the order of the
/// public query vars, those an extension added after them.
fn query_var_names(site: &Site, query: &HashMap<String, String>) -> Vec<String> {
    let added = crate::front::query_vars(site);
    let mut names: Vec<String> = rewrite::PUBLIC_QUERY_VARS
        .iter()
        .filter(|name| query.contains_key(**name))
        .map(|name| (*name).to_string())
        .collect();
    for name in added {
        if query.contains_key(&name) && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// `urlencode_query_args()`: the names and values URL-encoded, the arrays
/// through; what is neither text nor an array is dropped.
fn encoded(args: &[(Key, Value)]) -> Vec<(Key, Value)> {
    args.iter()
        .filter_map(|(name, value)| {
            let key = Key::from_php_string(urlencode(&name.to_php_string()));
            let value = match value {
                Value::Array(items) => Value::Array(encoded(items)),
                Value::String(text) => Value::String(urlencode(text)),
                Value::Int(_) | Value::Float(_) | Value::Bool(_) => {
                    Value::String(urlencode(&value.to_php_string()))
                }
                _ => return None,
            };
            Some((key, value))
        })
        .collect()
}
