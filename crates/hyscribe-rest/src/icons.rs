// SPDX-License-Identifier: AGPL-3.0-or-later

//! `WP_REST_Icons_Controller` and `WP_REST_Icon_Collections_Controller`:
//! `/wp/v2/icons` and `/wp/v2/icon-collections`, the registered icons of
//! the public collections as `WP_Icons_Registry` and
//! `WP_Icon_Collections_Registry` hold them. The registries' data is
//! `wordpress/wp-includes/icon-library.json` (collections and the icons'
//! labels and keywords) and `icons.json` (the sanitized SVG of each).

use std::sync::OnceLock;

use hyscribe_phpser::{Key, Value, json_decode};

use crate::abilities::{field, field_text, included};
use crate::fields::{Properties, fields_for_response, item_response};
use crate::request::{Arg, Params, Sanitize, arg, collection_args, typed};
use crate::response::{Response, RestError, list};
use crate::types::{can_edit_any, context_arg};
use crate::{Context, Endpoint};

const LIBRARY: &[u8] = include_bytes!("../../../wordpress/wp-includes/icon-library.json");
const CONTENT: &[u8] = include_bytes!("../../../wordpress/wp-includes/icons.json");

const ICONS: &str = "/wp/v2/icons";
const ICONS_OF: &str = "/wp/v2/icons/(?P<collection>[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?)";
const ICON: &str =
    "/wp/v2/icons/(?P<name>[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?/[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?)";
const COLLECTIONS: &str = "/wp/v2/icon-collections";
const COLLECTION: &str = "/wp/v2/icon-collections/(?P<slug>[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?)";

/// The collection slug's pattern of the collection parameter.
const SLUG_SCHEMA: &str = r#"{"type":"string","pattern":"^[a-z0-9]([a-z0-9_-]*[a-z0-9])?$"}"#;

const SHOWN: &[&str] = &["view", "edit", "embed"];

const ICON_PROPERTIES: &Properties = &[
    ("name", SHOWN),
    ("label", SHOWN),
    ("content", SHOWN),
    ("collection", SHOWN),
    ("keywords", SHOWN),
];

const COLLECTION_PROPERTIES: &Properties =
    &[("slug", SHOWN), ("label", SHOWN), ("description", SHOWN)];

fn library() -> &'static Value {
    static LIBRARY_VALUE: OnceLock<Value> = OnceLock::new();
    LIBRARY_VALUE.get_or_init(|| json_decode(LIBRARY).unwrap_or_default())
}

fn contents() -> &'static Value {
    static CONTENT_VALUE: OnceLock<Value> = OnceLock::new();
    CONTENT_VALUE.get_or_init(|| json_decode(CONTENT).unwrap_or_default())
}

fn registered(key: &str) -> &'static [(Key, Value)] {
    library()
        .get_str(key)
        .and_then(Value::as_array)
        .unwrap_or_default()
}

/// The public collections, in registration order.
fn collections() -> impl Iterator<Item = &'static Value> {
    registered("collections")
        .iter()
        .map(|(_, collection)| collection)
        .filter(|collection| collection.get_str("public") == Some(&Value::Bool(true)))
}

fn collection_named(slug: &[u8]) -> Option<&'static Value> {
    collections().find(|collection| field_text(collection, "slug") == slug)
}

/// The icons of the public collections, in registration order, each with
/// its content.
fn icons() -> impl Iterator<Item = &'static Value> {
    registered("icons")
        .iter()
        .map(|(_, icon)| icon)
        .filter(|icon| collection_named(&field_text(icon, "collection")).is_some())
}

/// The endpoints of the route `regex`, if one of these.
pub(crate) fn endpoints(regex: &str) -> Option<Vec<Endpoint>> {
    let items = |permission, callback, args| {
        Some(vec![Endpoint {
            args,
            permission,
            callback: Some(callback),
        }])
    };
    let listed = |extra: Option<Arg>| {
        let mut args = collection_args();
        args.extend(extra);
        args
    };
    match regex {
        ICONS => items(
            icons_permission,
            icon_items,
            listed(Some(typed("collection", SLUG_SCHEMA))),
        ),
        ICONS_OF => items(
            icons_permission,
            icon_items,
            listed(Some(typed("collection", SLUG_SCHEMA))),
        ),
        ICON => items(
            icons_permission,
            icon_item,
            vec![
                arg("name", r#"{"type":"string"}"#, false, Sanitize::Schema),
                context_arg(),
            ],
        ),
        COLLECTIONS => items(collections_permission, collection_items, listed(None)),
        COLLECTION => items(
            collections_permission,
            collection_item,
            vec![
                arg("slug", r#"{"type":"string"}"#, false, Sanitize::Schema),
                context_arg(),
            ],
        ),
        _ => None,
    }
}

/// `get_items_permissions_check()` of the icons.
fn icons_permission(context: &Context, _: &Params) -> Result<(), RestError> {
    permitted(
        context,
        "Sorry, you are not allowed to view the registered icons.",
    )
}

/// `get_items_permissions_check()` of the collections.
fn collections_permission(context: &Context, _: &Params) -> Result<(), RestError> {
    permitted(
        context,
        "Sorry, you are not allowed to view the registered icon collections.",
    )
}

fn permitted(context: &Context, message: &str) -> Result<(), RestError> {
    if can_edit_any(context) {
        return Ok(());
    }
    Err(context.forbidden("rest_cannot_view", message))
}

fn not_found(code: &'static str, what: &str, name: &[u8]) -> RestError {
    let name = String::from_utf8_lossy(name);
    RestError::status(code, &format!("{what} not found: \"{name}\"."), 404)
}

/// `get_items()` of the icons: one collection's, or all.
fn icon_items(context: &Context, params: &Params) -> Result<Response, RestError> {
    let slug = params.text("collection");
    let wanted = params
        .get("collection")
        .is_some()
        .then_some(slug.as_slice());
    if let Some(slug) = wanted
        && collection_named(slug).is_none()
    {
        return Err(not_found(
            "rest_icon_collection_not_found",
            "Icon collection",
            slug,
        ));
    }
    let search = params.get("search").filter(|search| !search.is_empty());
    let search = search.map(Value::to_php_string).unwrap_or_default();
    if context.head {
        return Ok(Response::new(list(Vec::new()), 200));
    }
    let data = icons()
        .filter(|icon| wanted.is_none_or(|slug| field_text(icon, "collection") == slug))
        .filter(|icon| search.is_empty() || matches_search(icon, &search))
        .map(|icon| prepare_icon(params, icon).into_data())
        .collect();
    Ok(Response::new(list(data), 200))
}

/// `icon_matches_search()`: the name, label or a keyword has the search,
/// as `stripos()` finds it.
fn matches_search(icon: &Value, search: &[u8]) -> bool {
    let search = search.to_ascii_lowercase();
    let has = |text: &[u8]| {
        let text = text.to_ascii_lowercase();
        text.windows(search.len()).any(|window| window == search)
    };
    let keywords = icon
        .get_str("keywords")
        .and_then(Value::as_array)
        .unwrap_or_default();
    has(&field_text(icon, "name"))
        || has(&field_text(icon, "label"))
        || keywords
            .iter()
            .any(|(_, keyword)| has(&keyword.to_php_string()))
}

/// `get_item()` of the icons.
fn icon_item(_: &Context, params: &Params) -> Result<Response, RestError> {
    let name = params.text("name");
    let found = icons().find(|icon| field_text(icon, "name") == name);
    let Some(icon) = found else {
        return Err(not_found("rest_icon_not_found", "Icon", &name));
    };
    Ok(prepare_icon(params, icon))
}

fn prepare_icon(params: &Params, icon: &Value) -> Response {
    let wanted = fields_for_response(params, ICON_PROPERTIES);
    let name = field(icon, "name");
    let content = || {
        contents()
            .get(&Key::String(field_text(icon, "name")))
            .cloned()
            .unwrap_or_default()
    };
    let keywords = || {
        let words = icon
            .get_str("keywords")
            .and_then(Value::as_array)
            .unwrap_or_default();
        list(words.iter().map(|(_, word)| word.clone()).collect())
    };
    let fields: [(&str, &dyn Fn() -> Value); 5] = [
        ("name", &|| name.clone()),
        ("label", &|| field(icon, "label")),
        ("content", &content),
        ("collection", &|| field(icon, "collection")),
        ("keywords", &keywords),
    ];
    let shown = included(&wanted, ICON_PROPERTIES);
    item_response(&fields, &shown, ICON_PROPERTIES, &params.context())
}

/// `get_items()` of the collections.
fn collection_items(context: &Context, params: &Params) -> Result<Response, RestError> {
    if context.head {
        return Ok(Response::new(list(Vec::new()), 200));
    }
    let data = collections()
        .map(|collection| prepare_collection(params, collection).into_data())
        .collect();
    Ok(Response::new(list(data), 200))
}

/// `get_item()` of the collections.
fn collection_item(_: &Context, params: &Params) -> Result<Response, RestError> {
    let slug = params.text("slug");
    match collection_named(&slug) {
        Some(collection) => Ok(prepare_collection(params, collection)),
        None => Err(not_found(
            "rest_icon_collection_not_found",
            "Icon collection",
            &slug,
        )),
    }
}

fn prepare_collection(params: &Params, collection: &Value) -> Response {
    let wanted = fields_for_response(params, COLLECTION_PROPERTIES);
    let fields: [(&str, &dyn Fn() -> Value); 3] = [
        ("slug", &|| field(collection, "slug")),
        ("label", &|| field(collection, "label")),
        ("description", &|| field(collection, "description")),
    ];
    let shown = included(&wanted, COLLECTION_PROPERTIES);
    item_response(&fields, &shown, COLLECTION_PROPERTIES, &params.context())
}
