// SPDX-License-Identifier: AGPL-3.0-or-later

//! The screens WordPress 7.2 builds with its boot package: the Font Library
//! (`font-library.php`) and Connectors (`options-connectors.php`). Each
//! prints a mount point and a script that starts `@wordpress/boot` over the
//! routes of its page; the data of those routes, from the build's route
//! registry and asset files, is exported by `reference/wordpress/export.sh`.

use std::sync::OnceLock;

use hyscribe_phpser::{Key, Value, json_decode, json_encode};
use hyscribe_render::head::{PageModule, json_hex_tag};

use crate::assets::Assets;
use crate::menu::Screen;
use crate::page::{Extras, Page, Request, admin_page_with, object, text as page_text};
use crate::plugins::active_plugins;
use crate::posts::PostsSite;
use crate::text;

/// The boot module and the routes of the built screens.
const BUILD: &[u8] = include_bytes!("../../../wordpress/wp-includes/build-pages.json");

/// `wp-includes/build/`, below the site's address.
const BUILD_URL: &str = "/wp-includes/build/";

/// The critical styles each screen prints before its mount point.
const CRITICAL: &str = include_str!("boot/critical.html");

/// The paths a boot screen preloads, as `wp_*_preload_data()` lists them.
pub const PRELOADS: [(&str, &str); 2] = [
    (
        "GET",
        "/?_fields=description,generate_animated_image_subsizes,gmt_offset,home,image_max_bit_depth,image_sizes,image_size_threshold,image_strip_meta,name,site_icon,site_icon_url,site_logo,timezone_string,url,page_for_posts,page_on_front,show_on_front",
    ),
    ("OPTIONS", "/wp/v2/settings"),
];

/// The preloads of a boot screen, in the form the REST answers take.
pub fn preload_paths() -> Vec<(&'static str, String)> {
    PRELOADS
        .iter()
        .map(|(method, path)| (*method, (*path).to_string()))
        .collect()
}

/// A screen of the boot package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boot {
    /// `font-library.php`.
    FontLibrary,
    /// `options-connectors.php`.
    Connectors,
}

impl Boot {
    /// The screen a request path (after `/hs-admin/`) names.
    pub fn of(screen: &str) -> Option<Boot> {
        match screen {
            "font-library" => Some(Boot::FontLibrary),
            "options-connectors" => Some(Boot::Connectors),
            _ => None,
        }
    }

    /// The page's slug in the build, which names its handles.
    fn slug(self) -> &'static str {
        match self {
            Boot::FontLibrary => "font-library",
            Boot::Connectors => "options-connectors",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Boot::FontLibrary => "Fonts",
            Boot::Connectors => "Connectors",
        }
    }

    fn parent_file(self) -> &'static str {
        match self {
            Boot::FontLibrary => "themes.php",
            Boot::Connectors => "options-general.php",
        }
    }
}

/// The build data, parsed once.
fn build() -> &'static Value {
    static BUILD_DATA: OnceLock<Value> = OnceLock::new();
    BUILD_DATA.get_or_init(|| json_decode(BUILD).unwrap_or_default())
}

/// A module's dependencies as the build lists them: ID and import type.
fn dependencies(entry: Option<&Value>) -> Vec<(String, String)> {
    entry
        .and_then(|entry| entry.get_str("module_dependencies"))
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .map(|(_, module)| {
            let field = |name: &str| {
                text(
                    &module
                        .get_str(name)
                        .map(Value::to_php_string)
                        .unwrap_or_default(),
                )
            };
            (field("id"), field("import"))
        })
        .collect()
}

fn version(entry: Option<&Value>) -> Option<String> {
    entry
        .and_then(|entry| entry.get_str("version"))
        .filter(|version| !matches!(version, Value::Bool(false)))
        .map(|version| text(&version.to_php_string()))
}

/// The routes of `screen` in registration order.
fn routes(screen: Boot) -> Vec<&'static Value> {
    build()
        .get_str("routes")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .map(|(_, route)| route)
        .filter(|route| {
            route.get_str("page").map(Value::to_php_string) == Some(screen.slug().into())
        })
        .collect()
}

/// A route's module IDs, `wp/routes/<name>/route` and `.../content`.
fn route_module(route: &Value, kind: &str) -> String {
    let name = route
        .get_str("name")
        .map(Value::to_php_string)
        .unwrap_or_default();
    format!("wp/routes/{}/{kind}", text(&name))
}

/// The modules the build registers for `screen`: each route's and its
/// content's, and the page's own, which depends on them.
fn modules(screen: Boot, data: Option<Value>) -> Vec<PageModule> {
    let mut own = Vec::new();
    let mut needs = vec![("@wordpress/boot".to_string(), "static".to_string())];
    for route in routes(screen) {
        for (kind, import) in [("route", "static"), ("content", "dynamic")] {
            let Some(entry) = route.get_str(kind) else {
                continue;
            };
            let id = route_module(route, kind);
            needs.push((id.clone(), import.to_string()));
            own.push(PageModule {
                src: format!(
                    "{BUILD_URL}routes/{}/{kind}.min.js",
                    text(
                        &route
                            .get_str("name")
                            .map(Value::to_php_string)
                            .unwrap_or_default()
                    )
                ),
                version: version(Some(entry)),
                dependencies: dependencies(Some(entry)),
                data: None,
                id,
            });
        }
    }
    own.push(PageModule {
        id: format!("{}-wp-admin", screen.slug()),
        src: format!("{BUILD_URL}pages/{}/loader.js", screen.slug()),
        version: None,
        dependencies: needs,
        data,
    });
    own
}

/// The routes as the page's start script gets them.
fn routes_json(screen: Boot) -> Value {
    let list = routes(screen)
        .into_iter()
        .zip(0..)
        .map(|(route, at)| {
            let mut entry = vec![(
                Key::String(b"path".to_vec()),
                route.get_str("path").cloned().unwrap_or_default(),
            )];
            for (kind, key) in [("content", "content_module"), ("route", "route_module")] {
                if route.get_str(kind).is_some() {
                    entry.push((
                        Key::String(key.into()),
                        page_text(&route_module(route, kind)),
                    ));
                }
            }
            (Key::Int(at), Value::Array(entry))
        })
        .collect();
    Value::Array(list)
}

/// The classic scripts the boot module needs, and its version.
fn boot_scripts() -> (Vec<String>, String) {
    let boot = build().get_str("boot");
    let deps = boot
        .and_then(|boot| boot.get_str("dependencies"))
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .map(|(_, handle)| text(&handle.to_php_string()))
        .collect();
    (deps, version(boot).unwrap_or_default())
}

/// The style `wp_*_wp_admin_enqueue_scripts()` registers and enqueues: the
/// group of the registered styles that have the boot module's scripts' names.
fn prerequisite_styles(screen: Boot, assets: &mut Assets) {
    let (deps, ver) = boot_scripts();
    let handle = format!("{}-wp-admin-prerequisites", screen.slug());
    let styles: Vec<String> = deps
        .into_iter()
        .filter(|dep| assets.is(false, dep, "registered") == Some(true))
        .collect();
    assets.register_style_group(&handle, &styles, &ver);
    assets.enqueue_style(&handle);
}

/// The script `wp_*_wp_admin_enqueue_scripts()` registers and enqueues: the
/// boot module's classic dependencies, and the code that starts the app on
/// them once the page has loaded.
fn prerequisite_script(screen: Boot, assets: &mut Assets) {
    let (deps, ver) = boot_scripts();
    let handle = format!("{}-wp-admin-prerequisites", screen.slug());
    assets.register_footer_script(&handle, &deps, &ver);
    let start = format!(
        "( ( mountId, routes, initModules ) => {{\n\tconst run = async () => {{\n\t\tconst mod = await import( \"@wordpress/boot\" );\n\t\tmod.initSinglePage( {{ mountId, routes, initModules }} );\n\t}};\n\tif ( document.readyState === \"loading\" ) {{\n\t\tdocument.addEventListener( \"DOMContentLoaded\", run );\n\t}} else {{\n\t\trun();\n\t}}\n}} )( \"{}-wp-admin-app\", {}, [] );",
        screen.slug(),
        text(&json_hex_tag(&routes_json(screen)))
    );
    assets.add_inline_script(&handle, "after", &start);
    assets.enqueue_script(&handle);
}

/// A connector's key, as the database holds it, for the Connectors screen.
fn connector(
    site: &dyn PostsSite,
    (name, description, kind): (&str, &str, &str),
    (setting, credentials, plugin): (&str, &str, &str),
) -> Value {
    let installed = site.plugin_files().iter().any(|file| file == plugin);
    let active = installed
        && active_plugins(site.option("active_plugins"))
            .is_some_and(|files| files.iter().any(|file| file == plugin));
    let key = site.option(setting).unwrap_or_default();
    let stored = !key.is_empty();
    let flag = |value: bool| Value::Bool(value);
    let authentication = object(vec![
        ("method", page_text("api_key")),
        ("settingName", page_text(setting)),
        ("credentialsUrl", page_text(credentials)),
        (
            "keySource",
            page_text(if stored { "database" } else { "none" }),
        ),
        ("isConnected", flag(stored)),
    ]);
    object(vec![
        ("name", page_text(name)),
        ("description", page_text(description)),
        ("logoUrl", Value::Null),
        ("type", page_text(kind)),
        ("authentication", authentication),
        (
            "plugin",
            object(vec![
                ("file", page_text(plugin)),
                ("isInstalled", flag(installed)),
                ("isActivated", flag(active)),
            ]),
        ),
    ])
}

/// What the Connectors screen's module gets with `wp_script_module_data()`.
fn connectors_data(site: &dyn PostsSite) -> Value {
    let list = [
        (
            "akismet",
            (
                "Akismet Anti-spam",
                "Protect your site from spam.",
                "spam_filtering",
            ),
            (
                "wordpress_api_key",
                "https://akismet.com/get/",
                "akismet/akismet.php",
            ),
        ),
        (
            "anthropic",
            ("Anthropic", "Text generation with Claude.", "ai_provider"),
            (
                "connectors_ai_anthropic_api_key",
                "https://platform.claude.com/settings/keys",
                "ai-provider-for-anthropic/plugin.php",
            ),
        ),
        (
            "google",
            (
                "Google",
                "Text and image generation with Gemini and Imagen.",
                "ai_provider",
            ),
            (
                "connectors_ai_google_api_key",
                "https://aistudio.google.com/api-keys",
                "ai-provider-for-google/plugin.php",
            ),
        ),
        (
            "openai",
            (
                "OpenAI",
                "Text and image generation with GPT and Dall-E.",
                "ai_provider",
            ),
            (
                "connectors_ai_openai_api_key",
                "https://platform.openai.com/api-keys",
                "ai-provider-for-openai/plugin.php",
            ),
        ),
    ];
    let connectors = list
        .into_iter()
        .map(|(id, about, key)| (id, connector(site, about, key)))
        .collect();
    object(vec![
        ("connectors", object(connectors)),
        ("isFileModDisabled", Value::Bool(true)),
    ])
}

/// The screen's page with `preloads`, the memo `preloaded()` gives; `None`
/// for a user the menu turns away.
pub fn boot_page(
    site: &dyn PostsSite,
    screen: Boot,
    preloads: &Value,
    request: &Request,
) -> Option<String> {
    let slug = screen.slug();
    let data = (screen == Boot::Connectors).then(|| connectors_data(site));
    let own = modules(screen, data);
    let queue = [format!("{slug}-wp-admin")];
    let styles = |assets: &mut Assets| prerequisite_styles(screen, assets);
    let more = |assets: &mut Assets| {
        let preload = format!(
            "wp.apiFetch.use( wp.apiFetch.createPreloadingMiddleware( {} ) );",
            text(&json_encode(preloads).unwrap_or_default())
        );
        assets.add_inline_script("wp-api-fetch", "after", &preload);
        prerequisite_script(screen, assets);
    };
    let extras = Extras {
        body_class: "",
        block_editor: false,
        modules: &queue,
        own_modules: &own,
        enqueued: Some(&styles),
        assets: Some(&more),
        footer: None,
    };
    let mount = format!(
        "\t<div class=\"wrap hide-if-js\">\n\t\t<h1 class=\"wp-heading-inline\">{}</h1>\n\t\t<div class=\"notice notice-error\"><p>This screen requires JavaScript. Enable JavaScript in your browser settings and reload the page.</p></div>\t</div>\n\t\t<div id=\"{slug}-wp-admin-app\" class=\"boot-layout-container\"></div>\n\t",
        screen.title()
    );
    let mut content = CRITICAL.replace("%app%", &format!("{slug}-wp-admin-app")) + &mount;
    if screen == Boot::Connectors {
        content += crate::tools::NOTICES;
    }
    let updates = crate::appearance::updates_settings(site, None);
    let script_data = [("updates", updates)];
    let page = Page {
        screen: Screen {
            pagenow: if screen == Boot::FontLibrary {
                "font-library.php"
            } else {
                "options-connectors.php"
            },
            typenow: "",
            taxonomy: "",
            parent_file: Some(screen.parent_file()),
            submenu_file: None,
            plugin_page: None,
        },
        id: slug,
        title: screen.title(),
        help: &[],
        sidebar: "",
        screen_options: "",
        styles: &[],
        scripts: if screen == Boot::Connectors {
            &["updates"]
        } else {
            &[]
        },
        late_scripts: &[],
        script_data: if screen == Boot::Connectors {
            &script_data
        } else {
            &[]
        },
        script_after: &[],
        late_styles: &[],
        admin_head: "",
        admin_footer: "",
        footer_scripts: "",
        content: &content,
        canonical: request.canonical,
        origin: request.origin,
        view: None,
    };
    admin_page_with(site, &page, request.browser, &extras)
}

#[cfg(test)]
mod tests;
