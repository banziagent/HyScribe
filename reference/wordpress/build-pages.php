<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The data of the screens WordPress builds with its boot package (the Font
// Library and Connectors), as `wordpress/wp-includes/build-pages.json`: the
// boot module's script and module dependencies, and each route of
// `wp-includes/build/routes/registry.php` with the version and module
// dependencies of its content and route modules, read from their asset
// files. Run in the PHP oracle's container by reference/wordpress/export.sh.
$build = '/var/www/html/wp-includes/build';
$asset = function ( $file ) {
	return is_file( $file ) ? require $file : null;
};
$boot   = $asset( '/var/www/html/wp-includes/js/dist/script-modules/boot/index.min.asset.php' );
$routes = array();
foreach ( require "$build/routes/registry.php" as $route ) {
	$entry = array(
		'name' => $route['name'],
		'path' => $route['path'],
		'page' => $route['page'],
	);
	foreach ( array( 'content', 'route' ) as $kind ) {
		$found = $route[ 'has_' . $kind ] ? $asset( "$build/routes/{$route['name']}/$kind.min.asset.php" ) : null;
		if ( $found ) {
			$entry[ $kind ] = array(
				'version'             => $found['version'] ?? false,
				'module_dependencies' => $found['module_dependencies'] ?? array(),
			);
		}
	}
	$routes[] = $entry;
}
echo json_encode( array(
	'boot'   => array(
		'version'             => $boot['version'],
		'dependencies'        => $boot['dependencies'],
		'module_dependencies' => $boot['module_dependencies'],
	),
	'routes' => $routes,
), JSON_UNESCAPED_SLASHES );
