<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Run inside the PHP WordPress 7.2 container by reference/wordpress/export.sh:
// prints, as JSON, what core registers through the Abilities API on a default
// install: the categories, each ability's label, description, category,
// schemas (and the schemas as the REST API gives clients), required capabilities and meta (the order of registration), and
// the settings `core/settings-get` exposes with their option, group, default
// and schema:
//   {"categories": [...], "abilities": [...], "settings": {<name>: {...}}}

require '/var/www/html/wp-load.php';

// Ipsum registers its design guide ability on `wp_abilities_api_init` only
// while it is the active theme, whichever theme the install runs: load its
// registration before the registry first builds.
$ipsum = get_theme_root() . '/ipsum/inc/abilities.php';
if ( 'ipsum' !== get_template() && is_readable( $ipsum ) ) {
	require_once $ipsum;
}

$categories = array();
foreach ( wp_get_ability_categories() as $category ) {
	$categories[] = array(
		'slug'        => $category->get_slug(),
		'label'       => $category->get_label(),
		'description' => $category->get_description(),
		'meta'        => $category->get_meta(),
	);
}

$abilities = array();
foreach ( wp_get_abilities() as $ability ) {
	$abilities[] = array(
		'name'                  => $ability->get_name(),
		'label'                 => $ability->get_label(),
		'description'           => $ability->get_description(),
		'category'              => $ability->get_category(),
		'input_schema'          => $ability->get_input_schema(),
		'output_schema'         => $ability->get_output_schema(),
		'client_input_schema'   => wp_prepare_json_schema_for_client( $ability->get_input_schema() ),
		'client_output_schema'  => wp_prepare_json_schema_for_client( $ability->get_output_schema() ),
		'required_capabilities' => $ability->get_required_capabilities(),
		'meta'                  => $ability->get_meta(),
		// An ability of the active theme: it is registered only while that theme is.
		'theme'                 => str_starts_with( $ability->get_name(), 'core/' ) ? null : strstr( $ability->get_name(), '/', true ),
	);
}

$settings = array();
$object   = new WP_Abilities_Settings();
$method   = new ReflectionMethod( $object, 'get_exposed_settings' );
$method->setAccessible( true );
foreach ( $method->invoke( $object ) as $name => $setting ) {
	$settings[ $name ] = $setting;
}

echo wp_json_encode(
	array(
		'categories' => $categories,
		'abilities'  => $abilities,
		'settings'   => $settings,
	),
	JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE
);
