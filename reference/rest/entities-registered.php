<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Run inside the PHP WordPress 7.2 container by reference/wordpress/export.sh:
// prints, as JSON, the definitions core registers through the entity actions
// and fields APIs, as the REST routes give them (wp_prepare_json_value_for_client()
// over the controller's schema), without their origin:
//   {"actions": {<script module folder>: {<action id>: definition}},
//    "fields": {<collection folder>: [definition, ...]}}
// The actions of each folder in the order of their folders, the fields in
// the alphabetical order of their folders, as the registries read them.

require '/var/www/html/wp-load.php';

$scripts = ABSPATH . WPINC . '/build/scripts';

$controller = new WP_REST_Entity_Fields_Controller();
$method     = new ReflectionMethod( $controller, 'get_field_schema' );
$method->setAccessible( true );
$schema = $method->invoke( $controller );

$out = array(
	'actions' => array(),
	'fields'  => array(),
);

foreach ( array( 'post_type_supports', 'page', 'wp_block', 'wp_template_part' ) as $module ) {
	$folders = glob( "$scripts/core-actions/$module/*", GLOB_ONLYDIR );
	sort( $folders );
	foreach ( $folders as $folder ) {
		$id                              = basename( $folder );
		$out['actions'][ $module ][ $id ] = array_merge( array( 'id' => $id ), require "$folder/action.php" );
	}
}

$registry = WP_Entity_Fields_Registry::get_instance();
foreach ( array( 'post_type_supports', 'page', 'wp_block', 'wp_template', 'wp_template_part', 'attachment', 'root_site' ) as $collection ) {
	$fields = array();
	foreach ( $registry->get_collection_fields( "$scripts/core-fields/$collection" ) as $field ) {
		$fields[] = wp_prepare_json_value_for_client( $field, $schema );
	}
	$out['fields'][ $collection ] = $fields;
}

echo wp_json_encode( $out, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE );
