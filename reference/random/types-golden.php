<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Which post types WordPress 7.2 makes randomable and publicly queryable from
// their registration arguments, as TSV rows of
//   arguments (JSON)<TAB>publicly_queryable<TAB>randomable
// for crates/hyscribe-http/tests/golden/random-types.tsv. Run in the PHP
// container: docker exec -i <container> php /dev/stdin < reference/random/types-golden.php
$_SERVER['HTTP_HOST'] = '127.0.0.1:8081';
require '/var/www/html/wp-load.php';
$cases = array(
	'{}',
	'{"public":true}',
	'{"public":true,"has_archive":true}',
	'{"has_archive":true}',
	'{"public":true,"publicly_queryable":false,"has_archive":true}',
	'{"public":true,"has_archive":"things"}',
	'{"public":true,"randomable":true}',
	'{"public":true,"has_archive":true,"randomable":false}',
	'{"randomable":true}',
	'{"randomable":null,"public":true,"has_archive":true}',
	'{"public":true,"has_archive":0}',
	'{"public":false,"publicly_queryable":true,"has_archive":true}',
	'{"publicly_queryable":true,"has_archive":"x"}',
	'{"public":"1","has_archive":"0"}',
	'{"public":1,"has_archive":1,"publicly_queryable":null}',
);
foreach ( $cases as $at => $json ) {
	$name   = 'rnd_t' . $at;
	$object = register_post_type( $name, json_decode( $json, true ) );
	printf( "%s\t%d\t%d\n", $json, (int) $object->publicly_queryable, (int) $object->randomable );
}
foreach ( array( 'post', 'page', 'attachment' ) as $name ) {
	$object = get_post_type_object( $name );
	printf( "core:%s\t%d\t%d\n", $name, (int) $object->publicly_queryable, (int) $object->randomable );
}
