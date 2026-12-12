// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Abilities API of core 7.2 and its REST namespace `wp-abilities/v1`:
//! `WP_REST_Abilities_V1_Categories_Controller`,
//! `WP_REST_Abilities_V1_List_Controller` and
//! `WP_REST_Abilities_V1_Run_Controller`, over the categories and abilities
//! core registers on a default install (`wordpress/wp-includes/abilities.json`,
//! exported by `reference/rest/abilities-registered.php`), whose callbacks
//! are in [`core`]. An extension registers none here yet.

use std::sync::OnceLock;

use hyscribe_phpser::{Key, Value, json_decode};

use crate::fields::{
    Properties, fields_for_response, is_field_included, item_response, links_wanted,
};
use crate::request::{Arg, Params, Sanitize, arg, typed};
use crate::response::{Response, RestError, list, pages_linked};
use crate::schema::{Checked, Refusal, sanitize_value_from_schema, validate_value_from_schema};
use crate::types::context_arg;
use crate::{Context, Endpoint};

mod content;
mod core;

const DATA: &[u8] = include_bytes!("../../../wordpress/wp-includes/abilities.json");

const CATEGORIES: &str = "/wp-abilities/v1/categories";
const CATEGORY: &str = "/wp-abilities/v1/categories/(?P<slug>[a-z0-9]+(?:-[a-z0-9]+)*)";
const ABILITIES: &str = "/wp-abilities/v1/abilities";
const ABILITY: &str = "/wp-abilities/v1/abilities/(?P<name>[a-zA-Z0-9\\-\\/]+)";
/// Whether `route` has `data_processing` off: its answer is the ability's
/// result, which `_fields` and response links leave unchanged.
pub(crate) fn serves_as_returned(route: &str) -> bool {
    route == RUN
}

const RUN: &str = "/wp-abilities/v1/abilities/(?P<name>[a-zA-Z0-9\\-\\/]+?)/run";

/// The schema's properties of an ability and their contexts.
const ABILITY_PROPERTIES: &Properties = &[
    ("name", &["view", "edit", "embed"]),
    ("label", &["view", "edit", "embed"]),
    ("description", &["view", "edit"]),
    ("category", &["view", "edit", "embed"]),
    ("required_capabilities", &["view", "edit"]),
    ("input_schema", &["view", "edit"]),
    ("output_schema", &["view", "edit"]),
    ("meta", &["view", "edit"]),
];

/// The schema's properties of an ability category and their contexts.
const CATEGORY_PROPERTIES: &Properties = &[
    ("slug", &["view", "edit", "embed"]),
    ("label", &["view", "edit", "embed"]),
    ("description", &["view", "edit"]),
    ("meta", &["view", "edit"]),
];

fn data() -> &'static Value {
    static DATA_VALUE: OnceLock<Value> = OnceLock::new();
    DATA_VALUE.get_or_init(|| json_decode(DATA).unwrap_or_default())
}

fn registered(key: &str) -> &'static [(Key, Value)] {
    data()
        .get_str(key)
        .and_then(Value::as_array)
        .unwrap_or_default()
}

pub(crate) fn field(item: &Value, key: &str) -> Value {
    item.get_str(key).cloned().unwrap_or_default()
}

pub(crate) fn field_text(item: &Value, key: &str) -> Vec<u8> {
    item.get_str(key)
        .and_then(Value::as_bytes)
        .unwrap_or_default()
        .to_vec()
}

/// Whether the abilities `ability` names are registered: an ability a theme
/// registers is there while the theme is the active one or its parent.
fn registered_now(context: &Context, ability: &Value) -> bool {
    let theme = field_text(ability, "theme");
    theme.is_empty()
        || ["template", "stylesheet"]
            .iter()
            .any(|option| context.option(option).is_some_and(|active| active == theme))
}

/// `wp_get_ability()` of a name, an ability registered now.
fn ability(context: &Context, name: &[u8]) -> Option<&'static Value> {
    registered_abilities(context).find(|ability| field_text(ability, "name") == name)
}

/// `wp_get_abilities()`: the abilities registered now, in registration order.
fn registered_abilities<'a>(context: &'a Context<'a>) -> impl Iterator<Item = &'static Value> + 'a {
    registered("abilities")
        .iter()
        .map(|(_, ability)| ability)
        .filter(|ability| registered_now(context, ability))
}

/// An ability shown in REST: its `meta.show_in_rest`.
fn shown(ability: &Value) -> bool {
    ability.get_path(&["meta", "show_in_rest"]) == Some(&Value::Bool(true))
}

fn collection_args() -> Vec<Arg> {
    vec![
        context_arg(),
        typed("page", r#"{"type":"integer","default":1,"minimum":1}"#),
        typed(
            "per_page",
            r#"{"type":"integer","default":50,"minimum":1,"maximum":100}"#,
        ),
    ]
}

fn name_arg() -> Arg {
    arg("name", r#"{"type":"string"}"#, false, Sanitize::Schema)
}

/// The endpoints of the route `regex`, if one of these.
pub(crate) fn endpoints(regex: &str) -> Option<Vec<Endpoint>> {
    let read: crate::Permission = read_permission;
    let endpoint = |args, callback| {
        Some(vec![Endpoint {
            args,
            permission: read,
            callback: Some(callback),
        }])
    };
    match regex {
        CATEGORIES => endpoint(collection_args(), categories),
        CATEGORY => endpoint(
            vec![
                arg("slug", r#"{"type":"string"}"#, false, Sanitize::Schema),
                context_arg(),
            ],
            category,
        ),
        ABILITIES => {
            let mut args = collection_args();
            args.extend(filter_args());
            endpoint(args, abilities)
        }
        ABILITY => endpoint(vec![name_arg(), context_arg()], single),
        RUN => Some(vec![Endpoint {
            args: vec![name_arg()],
            permission: run_permission,
            callback: Some(run),
        }]),
        _ => None,
    }
}

fn filter_args() -> Vec<Arg> {
    let annotation = r#"{"type":["boolean","null"]}"#;
    let meta = format!(
        r#"{{"type":"object","properties":{{"annotations":{{"type":"object","properties":{{"readonly":{annotation},"destructive":{annotation},"idempotent":{annotation}}},"additionalProperties":true}}}},"additionalProperties":true}}"#
    );
    vec![
        arg("category", r#"{"type":"string"}"#, true, Sanitize::Key),
        arg("namespace", r#"{"type":"string"}"#, true, Sanitize::Key),
        typed("meta", &meta),
        typed(
            "has_required_capabilities",
            r#"{"type":"boolean","default":false}"#,
        ),
    ]
}

/// `current_user_can( 'read' )`.
fn read_permission(context: &Context, _: &Params) -> Result<(), RestError> {
    if context.can("read") {
        return Ok(());
    }
    Err(context.forbidden("rest_forbidden", "Sorry, you are not allowed to do that."))
}

/// The rows of a collection's page, with its totals and links.
fn page_of(
    context: &Context,
    params: &Params,
    (route, items): (&str, Vec<&'static Value>),
    prepare: fn(&Context, &Params, &Value) -> Response,
) -> Response {
    let number = |key: &str, default: u64| {
        params.get(key).map_or(default, |value| {
            u64::try_from(value.to_int()).unwrap_or(default)
        })
    };
    let (page, per_page) = (number("page", 1), number("per_page", 50).max(1));
    let total = items.len() as u64;
    let pages = total.div_ceil(per_page);
    let mut response = if context.head {
        Response::new(Value::Array(Vec::new()), 200)
    } else {
        let skip = usize::try_from((page - 1).saturating_mul(per_page)).unwrap_or(usize::MAX);
        let take = usize::try_from(per_page).unwrap_or(usize::MAX);
        let data = items
            .into_iter()
            .skip(skip)
            .take(take)
            .map(|item| prepare(context, params, item).into_data())
            .collect();
        Response::new(list(data), 200)
    };
    // The page before is the one numbered under it, whatever the pages.
    let prev = i64::try_from(page.saturating_sub(1)).unwrap_or(i64::MAX);
    let query = (total, pages, i64::try_from(page).unwrap_or(i64::MAX));
    pages_linked(
        &mut response,
        query,
        prev,
        &params.get,
        &context.rest_url(route),
    );
    response.totals_as_strings();
    response
}

/// `get_items()` of the categories.
fn categories(context: &Context, params: &Params) -> Result<Response, RestError> {
    let items = registered("categories")
        .iter()
        .map(|(_, item)| item)
        .collect();
    Ok(page_of(
        context,
        params,
        (CATEGORIES_ROUTE, items),
        prepare_category,
    ))
}

const CATEGORIES_ROUTE: &str = "/wp-abilities/v1/categories";
const ABILITIES_ROUTE: &str = "/wp-abilities/v1/abilities";

/// `get_item()` of the categories.
fn category(context: &Context, params: &Params) -> Result<Response, RestError> {
    let slug = params.text("slug");
    let found = registered("categories")
        .iter()
        .map(|(_, item)| item)
        .find(|item| field_text(item, "slug") == slug);
    match found {
        Some(found) => Ok(prepare_category(context, params, found)),
        None => Err(RestError::status(
            "rest_ability_category_not_found",
            "Ability category not found.",
            404,
        )),
    }
}

fn prepare_category(context: &Context, params: &Params, category: &Value) -> Response {
    let wanted = fields_for_response(params, CATEGORY_PROPERTIES);
    let slug = String::from_utf8_lossy(&field_text(category, "slug")).into_owned();
    let fields: [(&str, &dyn Fn() -> Value); 4] = [
        ("slug", &|| field(category, "slug")),
        ("label", &|| field(category, "label")),
        ("description", &|| field(category, "description")),
        ("meta", &|| field(category, "meta")),
    ];
    let shown = included(&wanted, CATEGORY_PROPERTIES);
    let mut response = item_response(&fields, &shown, CATEGORY_PROPERTIES, &params.context());
    if links_wanted(&wanted) {
        crate::self_link(
            context,
            &mut response,
            &format!("{CATEGORIES_ROUTE}/{slug}"),
        );
        response.add_link("collection", context.rest_url(CATEGORIES_ROUTE));
        response.add_link(
            "abilities",
            context.rest_url(&format!("{ABILITIES_ROUTE}?category={slug}")),
        );
    }
    response
}

/// `_wp_get_abilities_match_meta()`.
fn match_meta(meta: &Value, conditions: &[(Key, Value)]) -> bool {
    conditions.iter().all(|(key, wanted)| {
        let Some(held) = meta.get(key) else {
            return false;
        };
        match wanted {
            Value::Array(inner) => match_meta(held, inner),
            wanted => held == wanted,
        }
    })
}

/// `wp_get_abilities()` of the arguments the list route sends: the
/// abilities shown in REST that match its filters.
fn matching(context: &Context, params: &Params) -> Vec<&'static Value> {
    let category = params.text("category");
    let namespace = params.text("namespace");
    let mut conditions: Vec<(Key, Value)> = params
        .get("meta")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter(|(key, _)| key.to_php_string() != b"show_in_rest")
        .cloned()
        .collect();
    conditions.push((Key::String(b"show_in_rest".to_vec()), Value::Bool(true)));
    let capable = params
        .get("has_required_capabilities")
        .is_some_and(|value| !value.is_empty());
    let prefix = {
        let trimmed = namespace.strip_suffix(b"/").unwrap_or(&namespace);
        [trimmed, b"/"].concat()
    };
    registered_abilities(context)
        .filter(|ability| category.is_empty() || field_text(ability, "category") == category)
        .filter(|ability| namespace.is_empty() || field_text(ability, "name").starts_with(&prefix))
        .filter(|ability| match_meta(&field(ability, "meta"), &conditions))
        .filter(|ability| !capable || required(ability).iter().all(|cap| context.can(cap)))
        .collect()
}

/// The capabilities an ability requires.
fn required(ability: &Value) -> Vec<String> {
    ability
        .get_str("required_capabilities")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .map(|(_, cap)| String::from_utf8_lossy(&cap.to_php_string()).into_owned())
        .collect()
}

/// `get_items()` of the abilities.
fn abilities(context: &Context, params: &Params) -> Result<Response, RestError> {
    let items = matching(context, params);
    Ok(page_of(
        context,
        params,
        (ABILITIES_ROUTE, items),
        prepare_ability,
    ))
}

/// `get_item()` of the abilities.
fn single(context: &Context, params: &Params) -> Result<Response, RestError> {
    match ability(context, &params.text("name")).filter(|found| shown(found)) {
        Some(found) => Ok(prepare_ability(context, params, found)),
        None => Err(not_found()),
    }
}

fn not_found() -> RestError {
    RestError::status("rest_ability_not_found", "Ability not found.", 404)
}

fn prepare_ability(context: &Context, params: &Params, ability: &Value) -> Response {
    let wanted = fields_for_response(params, ABILITY_PROPERTIES);
    let name = String::from_utf8_lossy(&field_text(ability, "name")).into_owned();
    let fields: [(&str, &dyn Fn() -> Value); 8] = [
        ("name", &|| field(ability, "name")),
        ("label", &|| field(ability, "label")),
        ("description", &|| field(ability, "description")),
        ("category", &|| field(ability, "category")),
        ("required_capabilities", &|| {
            field(ability, "required_capabilities")
        }),
        ("input_schema", &|| {
            objects(field(ability, "client_input_schema"))
        }),
        ("output_schema", &|| {
            objects(field(ability, "client_output_schema"))
        }),
        ("meta", &|| field(ability, "meta")),
    ];
    let shown = included(&wanted, ABILITY_PROPERTIES);
    let mut response = item_response(&fields, &shown, ABILITY_PROPERTIES, &params.context());
    if links_wanted(&wanted) {
        crate::self_link(context, &mut response, &format!("{ABILITIES_ROUTE}/{name}"));
        response.add_link("collection", context.rest_url(ABILITIES_ROUTE));
        response.add_link(
            "wp:action-run",
            context.rest_url(&format!("{ABILITIES_ROUTE}/{name}/run")),
        );
    }
    response
}

/// The properties `wanted` asks for whole or by a nested field, as
/// `rest_is_field_included()` has it.
pub(crate) fn included(wanted: &[Vec<u8>], properties: &Properties) -> Vec<Vec<u8>> {
    let named = |name: &str| is_field_included(name, wanted);
    properties
        .iter()
        .filter(|(name, _)| named(name))
        .map(|(name, _)| name.as_bytes().to_vec())
        .collect()
}

/// A client schema as PHP encodes it: the empty default an object schema
/// has stays `{}`, which the data's arrays cannot tell from `[]`.
fn objects(schema: Value) -> Value {
    let Value::Array(entries) = schema else {
        return schema;
    };
    let object_typed = |entries: &[(Key, Value)]| {
        let ty = entries
            .iter()
            .find(|(key, _)| *key == Key::String(b"type".to_vec()));
        matches!(ty, Some((_, ty)) if ty.to_php_string() == b"object")
    };
    let typed = object_typed(&entries);
    Value::Array(
        entries
            .into_iter()
            .map(|(key, value)| {
                let empty = matches!(&value, Value::Array(inner) if inner.is_empty());
                let value = if typed && empty && key == Key::String(b"default".to_vec()) {
                    object_of(Vec::new())
                } else {
                    objects(value)
                };
                (key, value)
            })
            .collect(),
    )
}

/// `ensure_error_status()`.
fn invalid_input(name: &[u8], reason: &str) -> RestError {
    let message = format!(
        "Ability \"{}\" has invalid input. Reason: {reason}",
        String::from_utf8_lossy(name)
    );
    RestError::status("ability_invalid_input", &message, 400)
}

/// `WP_Ability::prepare_input()`: the default for no input, the input
/// validated, then sanitized, and validated again if sanitizing changed it.
fn prepare_input(ability: &Value, input: Value) -> Result<Value, RestError> {
    let name = field_text(ability, "name");
    let schema = field(ability, "input_schema");
    let mut input = input;
    if input == Value::Null
        && let Some(default) = schema.get_str("default")
    {
        input = default.clone();
    }
    let reason = |refusal: Refusal| match refusal.0 {
        Some(error) => invalid_input(&name, &error.message),
        None => RestError::not_ported(),
    };
    if schema.is_empty() {
        if input == Value::Null {
            return Ok(input);
        }
        let message = format!(
            "Ability \"{}\" does not define an input schema required to validate the provided input.",
            String::from_utf8_lossy(&name)
        );
        return Err(RestError::status(
            "ability_missing_input_schema",
            &message,
            400,
        ));
    }
    validate_value_from_schema(&input, &schema, "input").map_err(reason)?;
    if input == Value::Null {
        return Ok(input);
    }
    sanitize_value_from_schema(&input, &schema, "input")
        .and_then(|sanitized| revalidated(sanitized, &input, &schema))
        .map_err(reason)
}

/// The sanitized input, validated again where sanitizing changed it.
fn revalidated(sanitized: Value, input: &Value, schema: &Value) -> Checked<Value> {
    if sanitized == *input {
        return Ok(sanitized);
    }
    validate_value_from_schema(&sanitized, schema, "input").map(|()| sanitized)
}

/// The `input` the request gives: the query's for a GET or DELETE, else the
/// JSON body's.
fn request_input(params: &Params) -> Value {
    let source = if matches!(params.method.as_str(), "GET" | "DELETE") {
        &params.get
    } else {
        &params.json
    };
    let key = Key::String(b"input".to_vec());
    source
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

/// `validate_request_method()`.
fn method_permission(method: &str, annotations: &Value) -> Result<(), RestError> {
    let set = |key: &str| {
        annotations
            .get_str(key)
            .is_some_and(|value| !value.is_empty())
    };
    let (expected, message) = if set("readonly") {
        ("GET", "Read-only abilities require GET method.")
    } else if set("destructive") && set("idempotent") {
        (
            "DELETE",
            "Abilities that perform destructive actions require DELETE method.",
        )
    } else {
        (
            "POST",
            "Abilities that perform updates require POST method.",
        )
    };
    if expected == method {
        Ok(())
    } else {
        Err(RestError::status(
            "rest_ability_invalid_method",
            message,
            405,
        ))
    }
}

/// `check_ability_permissions()`.
fn run_permission(context: &Context, params: &Params) -> Result<(), RestError> {
    let found = ability(context, &params.text("name")).filter(|found| shown(found));
    let found = found.ok_or_else(not_found)?;
    method_permission(&params.method, &field(&field(found, "meta"), "annotations"))?;
    let input = prepare_input(found, request_input(params))?;
    if permitted(context, found, &input) {
        Ok(())
    } else {
        let message = "Sorry, you are not allowed to execute this ability.";
        Err(context.forbidden("rest_ability_cannot_execute", message))
    }
}

/// `WP_Ability::check_permissions()`: the required capabilities, then the
/// ability's own permission callback.
fn permitted(context: &Context, ability: &Value, input: &Value) -> bool {
    if !required(ability).iter().all(|cap| context.can(cap)) {
        return false;
    }
    core::permitted(context, &field_text(ability, "name"), input)
}

/// `execute_ability()`.
fn run(context: &Context, params: &Params) -> Result<Response, RestError> {
    let found = ability(context, &params.text("name")).ok_or_else(not_found)?;
    let input = prepare_input(found, request_input(params))?;
    if !permitted(context, found, &input) {
        let message = format!(
            "Ability \"{}\" does not have necessary permission.",
            String::from_utf8_lossy(&field_text(found, "name"))
        );
        return Err(RestError::status(
            "ability_invalid_permissions",
            &message,
            500,
        ));
    }
    let result = core::execute(context, &field_text(found, "name"), &input)?;
    let schema = field(found, "output_schema");
    Ok(Response::new(prepared(result, &schema), 200))
}

/// `wp_prepare_json_value_for_client()`: an empty array an object schema
/// types becomes an object, each property and item by its schema.
pub(crate) fn prepared(value: Value, schema: &Value) -> Value {
    let Value::Array(entries) = value else {
        return value;
    };
    let types: Vec<Vec<u8>> = match schema.get_str("type") {
        Some(Value::Array(types)) => types.iter().map(|(_, ty)| ty.to_php_string()).collect(),
        Some(ty) => vec![ty.to_php_string()],
        None => Vec::new(),
    };
    let has = |ty: &[u8]| types.iter().any(|known| known == ty);
    let is_list = entries
        .iter()
        .enumerate()
        .all(|(at, (key, _))| *key == Key::Int(at as i64));
    if entries.is_empty() && has(b"object") && !has(b"array") {
        return object_of(Vec::new());
    }
    if has(b"object") && (!has(b"array") || !is_list) {
        let properties = schema.get_str("properties");
        let additional = schema
            .get_str("additionalProperties")
            .filter(|v| matches!(v, Value::Array(_)));
        let entries = entries
            .into_iter()
            .map(|(key, item)| {
                let found = properties
                    .and_then(|properties| properties.get(&key))
                    .filter(|property| matches!(property, Value::Array(_)))
                    .or(additional);
                let item = match found {
                    Some(found) => prepared(item, found),
                    None => item,
                };
                (key, item)
            })
            .collect();
        return Value::Array(entries);
    }
    if has(b"array")
        && let Some(items @ Value::Array(_)) = schema.get_str("items")
    {
        return Value::Array(
            entries
                .into_iter()
                .map(|(key, item)| (key, prepared(item, items)))
                .collect(),
        );
    }
    Value::Array(entries)
}

/// `(object) array()`.
pub(crate) fn object_of(properties: Vec<(Key, Value)>) -> Value {
    Value::Object {
        class: b"stdClass".to_vec(),
        properties,
    }
}

#[cfg(test)]
mod tests;
