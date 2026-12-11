// SPDX-License-Identifier: AGPL-3.0-or-later

//! The abilities core registers: the permission and execute callbacks of
//! `core/get-site-info`, `core/get-user-info`, `core/get-environment-info`,
//! `core/settings-get`, `core/users-query` and `core/content-query`
//! (`wp-includes/abilities.php` and `wp-includes/abilities/`).

use hyscribe_model::{UserOrder, UserQuery};
use hyscribe_phpser::{Key, Value};
use hyscribe_render::date::{format_unix, strtotime};
use hyscribe_render::formatting::is_email;

use super::{data, field, field_text, object_of};
use crate::Context;
use crate::response::{RestError, int, list, object, text};
use crate::schema::{sanitize_value_from_schema, validate_value_from_schema};
use crate::users::{avatar_urls, meta_value, user_locale, user_roles};

const VERSION: &str = include_str!("../../../../wordpress/VERSION");

/// `WP_Abilities_Users::MAX_PER_PAGE`.
const MAX_PER_PAGE: i64 = 100;

pub(super) fn key(name: &str) -> Key {
    Key::String(name.as_bytes().to_vec())
}

/// `rest_sanitize_object()` of an input: its entries, none for a value not
/// an object.
pub(super) fn entries(input: &Value) -> &[(Key, Value)] {
    input.as_array().unwrap_or_default()
}

pub(super) fn member<'a>(input: &'a Value, name: &str) -> Option<&'a Value> {
    entries(input)
        .iter()
        .find(|(known, _)| *known == key(name))
        .map(|(_, value)| value)
}

/// `rest_sanitize_array( $input['fields'] ?? array() )`, as strings.
pub(super) fn strings(value: Option<&Value>) -> Vec<Vec<u8>> {
    value
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .map(|(_, item)| item.to_php_string())
        .collect()
}

/// Each requested field in order, or every field with none requested, as
/// an object of what `value` gives.
fn requested(input: &Value, all: &[&str], value: &dyn Fn(&str) -> Value) -> Value {
    let asked = strings(member(input, "fields"));
    let names: Vec<String> = if asked.is_empty() {
        all.iter().map(|name| (*name).to_string()).collect()
    } else {
        asked
            .iter()
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect()
    };
    let mut result: Vec<(Key, Value)> = Vec::new();
    for name in names {
        let item = value(&name);
        match result.iter_mut().find(|(known, _)| *known == key(&name)) {
            Some((_, held)) => *held = item,
            None => result.push((key(&name), item)),
        }
    }
    Value::Array(result)
}

/// The permission callback of an ability, true without one.
pub(super) fn permitted(context: &Context, name: &[u8], input: &Value) -> Result<bool, RestError> {
    Ok(match name {
        b"core/get-user-info" => context.user != 0,
        b"core/users-query" => users_permission(context, input),
        b"core/content-query" => return content_permission(context, input),
        _ => true,
    })
}

/// The execute callback of an ability.
pub(super) fn execute(context: &Context, name: &[u8], input: &Value) -> Result<Value, RestError> {
    match name {
        b"core/get-site-info" => Ok(site_info(context, input)),
        b"core/get-user-info" => Ok(user_info(context, input)),
        b"core/settings-get" => Ok(settings(context, input)),
        b"core/users-query" => users_query(context, input),
        b"core/content-query" => super::content::query(context, input),
        _ => Err(RestError::not_ported()),
    }
}

fn site_info(context: &Context, input: &Value) -> Value {
    const FIELDS: [&str; 8] = [
        "name",
        "description",
        "url",
        "wpurl",
        "admin_email",
        "charset",
        "language",
        "version",
    ];
    let option = |name: &str| text(context.option(name).unwrap_or_default());
    requested(input, &FIELDS, &|name| match name {
        "name" => option("blogname"),
        "description" => option("blogdescription"),
        "url" => text(context.site.reads().home_url()),
        "wpurl" => option("siteurl"),
        "admin_email" => option("admin_email"),
        "charset" => text("UTF-8"),
        "language" => text(site_locale(context).replace('_', "-")),
        "version" => text(VERSION.trim()),
        _ => Value::Null,
    })
}

/// `get_locale()`.
fn site_locale(context: &Context) -> String {
    let locale = context.option("WPLANG").filter(|locale| !locale.is_empty());
    String::from_utf8_lossy(&locale.unwrap_or_else(|| b"en_US".to_vec())).into_owned()
}

fn user_info(context: &Context, input: &Value) -> Value {
    const FIELDS: [&str; 11] = [
        "id",
        "display_name",
        "user_nicename",
        "user_login",
        "roles",
        "locale",
        "first_name",
        "last_name",
        "nickname",
        "description",
        "user_url",
    ];
    let user = context.site.user(context.user).unwrap_or_default();
    let all = requested(input, &FIELDS, &|name| match name {
        "id" => int(context.user),
        "display_name" => text(user.display_name.clone()),
        "user_nicename" => text(user.nicename.clone()),
        "user_login" => text(user.login.clone()),
        "roles" => user_roles(context, context.user),
        "locale" => user_locale(context, context.user),
        "first_name" => text(user.first_name.clone()),
        "last_name" => text(user.last_name.clone()),
        "nickname" => meta_value(context, context.user, "nickname"),
        "description" => text(user.description.clone()),
        "user_url" => text(user.url.clone()),
        _ => Value::Null,
    });
    // `array_intersect_key( $all, array_flip( $requested_fields ) )` keeps
    // the order of `$all`.
    let asked = strings(member(input, "fields"));
    let kept = FIELDS
        .iter()
        .filter(|name| asked.is_empty() || asked.iter().any(|asked| asked == name.as_bytes()))
        .filter_map(|name| all.get_str(name).map(|value| (key(name), value.clone())))
        .collect();
    Value::Array(kept)
}

/// `execute_settings_get()`.
fn settings(context: &Context, input: &Value) -> Value {
    let group = member(input, "group")
        .and_then(Value::as_bytes)
        .unwrap_or_default();
    let fields = strings(member(input, "fields"));
    let mut result = Vec::new();
    let exposed = data()
        .get_str("settings")
        .and_then(Value::as_array)
        .unwrap_or_default();
    for (name, setting) in exposed {
        let name = name.to_php_string();
        if !group.is_empty() && field_text(setting, "group") != group {
            continue;
        }
        if !fields.is_empty() && !fields.contains(&name) {
            continue;
        }
        let schema = field(setting, "schema");
        let option = String::from_utf8_lossy(&field_text(setting, "option")).into_owned();
        let mut value = match context.option(&option) {
            Some(stored) => crate::unserialized(&stored),
            None => field(setting, "default"),
        };
        if value == Value::Null {
            continue;
        }
        let boolean = schema.get_str("type").and_then(Value::as_bytes) == Some(b"boolean");
        if boolean && value == text("") {
            value = Value::Bool(false);
        }
        if validate_value_from_schema(&value, &schema, "").is_err() {
            continue;
        }
        let Ok(sanitized) = sanitize_value_from_schema(&value, &schema, "") else {
            continue;
        };
        if validate_value_from_schema(&sanitized, &schema, "").is_err() {
            continue;
        }
        let is_object = schema.get_str("type").and_then(Value::as_bytes) == Some(b"object");
        let sanitized = match sanitized {
            Value::Array(properties) if is_object => object_of(properties),
            other => other,
        };
        result.push((Key::String(name), sanitized));
    }
    if result.is_empty() {
        object_of(Vec::new())
    } else {
        Value::Array(result)
    }
}

pub(super) fn int_of(value: &Value) -> Option<i64> {
    match value {
        Value::Int(number) => Some(*number),
        _ => None,
    }
}

/// `check_permission()` of `core/users-query`.
fn users_permission(context: &Context, input: &Value) -> bool {
    if context.user == 0 {
        return false;
    }
    let where_ = member(input, "where");
    let filled = |name: &str| {
        where_
            .and_then(|w| member(w, name))
            .is_some_and(|v| !v.is_empty())
    };
    !(filled("roles") || filled("usernames")) || context.can("list_users")
}

/// `invalid_filter_error()` of the users ability.
fn invalid_filter(param: &str, message: &str) -> RestError {
    invalid_filter_of("users_invalid_filter", param, message)
}

/// `invalid_filter_error()` of an ability, by its code.
pub(super) fn invalid_filter_of(code: &'static str, param: &str, message: &str) -> RestError {
    let mut error = RestError::status(code, message, 400);
    error.data = object([
        ("status", int(400)),
        ("params", Value::Array(vec![(key(param), text(message))])),
    ]);
    error
}

/// `rest_is_field_included()` of a path in the requested fields.
pub(super) fn included(path: &str, fields: &[Vec<u8>]) -> bool {
    let fields: Vec<Vec<u8>> = fields.to_vec();
    crate::fields::is_field_included(path, &fields)
}

fn users_query(context: &Context, input: &Value) -> Result<Value, RestError> {
    let mut fields = strings(member(input, "fields"));
    if fields.is_empty() {
        fields = ["id", "name", "link", "slug", "avatar_urls"]
            .iter()
            .map(|name| name.as_bytes().to_vec())
            .collect();
    }
    if !fields.iter().any(|field| field == b"id") {
        fields.insert(0, b"id".to_vec());
    }
    let empty = Value::Array(Vec::new());
    let where_ = member(input, "where").unwrap_or(&empty);
    let pagination = member(input, "pagination").unwrap_or(&empty);
    let page = member(pagination, "page")
        .and_then(int_of)
        .filter(|page| *page >= 1)
        .unwrap_or(1);
    let mut query = UserQuery {
        caps_key: format!("{}capabilities", context.site.table_prefix()),
        order: (UserOrder::Login, false),
        ..UserQuery::default()
    };
    let mut listed = false;
    if let Some(ids) = member(where_, "ids") {
        let mut unique: Vec<u64> = Vec::new();
        for id in entries(ids).iter().filter_map(|(_, id)| int_of(id)) {
            match u64::try_from(id) {
                Ok(id) if id >= 1 && !unique.contains(&id) => unique.push(id),
                _ => {}
            }
        }
        let ids = unique;
        if ids.is_empty() {
            return Err(invalid_filter(
                "where[ids]",
                "The ids filter must list one or more valid values.",
            ));
        }
        query.include = ids;
        listed = true;
    }
    if let Some(slugs) = member(where_, "slugs") {
        let slugs: Vec<Vec<u8>> = strings(Some(slugs))
            .into_iter()
            .filter(|slug| !slug.is_empty())
            .collect();
        if slugs.is_empty() {
            return Err(invalid_filter(
                "where[slugs]",
                "The slugs filter must list one or more valid values.",
            ));
        }
        query.nicenames = slugs;
        listed = true;
    }
    if let Some(names) = member(where_, "usernames") {
        let names: Vec<Vec<u8>> = strings(Some(names))
            .into_iter()
            .filter(|name| !name.is_empty())
            .collect();
        if names.is_empty() {
            return Err(invalid_filter(
                "where[usernames]",
                "The usernames filter must list one or more valid values.",
            ));
        }
        query.logins = names;
        listed = true;
    }
    let default_per_page = if listed { MAX_PER_PAGE } else { 10 };
    let per_page = member(pagination, "per_page")
        .and_then(int_of)
        .filter(|per_page| *per_page >= 1)
        .unwrap_or(default_per_page)
        .min(MAX_PER_PAGE);
    if let Some(roles) = member(where_, "roles") {
        let roles: Vec<String> = strings(Some(roles))
            .into_iter()
            .map(|role| String::from_utf8_lossy(&role).into_owned())
            .collect();
        if roles.is_empty() {
            return Err(invalid_filter(
                "where[roles]",
                "The roles filter must list one or more role names.",
            ));
        }
        if !context.can("list_users") {
            let message = "Sorry, you are not allowed to filter users by role.";
            return Err(context.forbidden("users_cannot_filter_by_role", message));
        }
        query.roles = roles;
    }
    let can_list = context.can("list_users");
    let viewable: Vec<String> = crate::types::shown_in_rest()
        .filter(|(name, _)| crate::types::viewable(&String::from_utf8_lossy(&name.to_php_string())))
        .map(|(name, _)| String::from_utf8_lossy(&name.to_php_string()).into_owned())
        .collect();
    let published = member(where_, "has_published_posts");
    let requested_types = match published {
        Some(Value::Array(types)) => Some(
            types
                .iter()
                .map(|(_, ty)| String::from_utf8_lossy(&ty.to_php_string()).into_owned())
                .filter(|ty| viewable.contains(ty))
                .collect::<Vec<_>>(),
        ),
        Some(_) => Some(viewable.clone()),
        None => None,
    };
    if requested_types.is_some() || !can_list {
        let types = requested_types.unwrap_or_else(|| viewable.clone());
        if types.is_empty() {
            return Ok(users_output(Vec::new(), 0, 0));
        }
        query.published = Some(types);
    }
    let total = context.site.count_users(&query);
    let per_page_count = u64::try_from(per_page).unwrap_or(10);
    let pages = total.div_ceil(per_page_count);
    if total > 0 && u64::try_from(page).unwrap_or(1) > pages {
        let message = "The page number requested is larger than the number of pages available.";
        return Err(RestError::status("users_invalid_page_number", message, 404));
    }
    query.limit = Some(per_page_count);
    query.offset = (u64::try_from(page).unwrap_or(1) - 1) * per_page_count;
    let items = context
        .site
        .users(&query)
        .iter()
        .map(|user| format_user(context, user, &fields))
        .collect();
    Ok(users_output(items, total, pages))
}

fn users_output(items: Vec<Value>, total: u64, pages: u64) -> Value {
    object([
        ("items", list(items)),
        (
            "pagination",
            object([("total", int(total)), ("total_pages", int(pages))]),
        ),
    ])
}

/// `format_user()`.
fn format_user(context: &Context, user: &hyscribe_model::User, fields: &[Vec<u8>]) -> Value {
    let sensitive = context.user == user.id || context.can_for("edit_user", user.id);
    let wanted = |path: &str| included(path, fields);
    let mut data: Vec<(Key, Value)> = Vec::new();
    let mut put = |name: &str, value: Value| data.push((key(name), value));
    if wanted("id") {
        put("id", int(user.id));
    }
    if wanted("name") {
        put("name", text(user.display_name.clone()));
    }
    if wanted("description") {
        put("description", text(user.description.clone()));
    }
    if wanted("url") {
        put("url", text(user.url.clone()));
    }
    if wanted("link") {
        put("link", text(context.site.author_link(user)));
    }
    if wanted("slug") {
        put("slug", text(user.nicename.clone()));
    }
    if wanted("avatar_urls") && crate::comments::shows_avatars(context) {
        let urls = avatar_urls(
            context,
            &user.email,
            &hyscribe_render::user_name(user),
            true,
        );
        put("avatar_urls", urls);
    }
    if sensitive {
        if wanted("username") {
            put("username", text(user.login.clone()));
        }
        if wanted("email") {
            let valid = is_email(&user.email);
            put(
                "email",
                if valid {
                    text(user.email.clone())
                } else {
                    Value::Null
                },
            );
        }
        if wanted("first_name") {
            put("first_name", text(user.first_name.clone()));
        }
        if wanted("last_name") {
            put("last_name", text(user.last_name.clone()));
        }
        if wanted("nickname") {
            put("nickname", meta_value(context, user.id, "nickname"));
        }
        if wanted("locale") {
            put("locale", user_locale(context, user.id));
        }
        let date = context.site.user_registered(user.id);
        let unix = strtotime(&date);
        let mut registered = Vec::new();
        for (name, zone) in [
            ("site", context.zone()),
            ("gmt", hyscribe_render::date::Zone::Utc),
        ] {
            if wanted(&format!("registered.{name}")) {
                let shown = unix.map_or(Value::Null, |unix| text(format_unix("c", unix, zone)));
                registered.push((key(name), shown));
            }
        }
        if !registered.is_empty() {
            put("registered", Value::Array(registered));
        }
        if wanted("roles") {
            put("roles", user_roles(context, user.id));
        }
    }
    Value::Array(data)
}

/// `check_permission()` of `core/content-query`.
fn content_permission(context: &Context, input: &Value) -> Result<bool, RestError> {
    if context.user == 0 {
        return Ok(false);
    }
    let Some(where_) = member(input, "where") else {
        return Ok(true);
    };
    if !matches!(where_, Value::Array(_)) {
        return Ok(true);
    }
    // The post types shown to abilities: `post` and `page`.
    let kind = member(where_, "type")
        .and_then(Value::as_bytes)
        .unwrap_or_default();
    if !matches!(kind, b"post" | b"page") {
        return Ok(false);
    }
    let cap = crate::types::post_type(&String::from_utf8_lossy(kind))
        .and_then(|fields| fields.get_path(&["capabilities", "edit_posts"]))
        .and_then(Value::as_bytes)
        .map(|cap| String::from_utf8_lossy(cap).into_owned())
        .unwrap_or_default();
    let statuses = strings(member(where_, "status").filter(|v| matches!(v, Value::Array(_))));
    let statuses = if statuses.is_empty() {
        match member(where_, "status").and_then(Value::as_bytes) {
            Some(status) => vec![status.to_vec()],
            None => Vec::new(),
        }
    } else {
        statuses
    };
    Ok(statuses
        .iter()
        .all(|status| matches!(status.as_slice(), b"publish" | b"private") || context.can(&cap)))
}
