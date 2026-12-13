<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for wp_feed_namespaces() of WordPress 7.2: what a feed's root
// element prints for each feed type with the `wp_feed_namespaces` filter
// answering as each case does. Lines are
//   type<TAB>hex(serialize( the filter's answer ), or - with no filter)<TAB>hex(the printed attributes)
// Only reads.

define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';

$cases = array(
	'none'      => null,
	'added'     => static fn( $d ) => array_merge( $d, array( 'georss' => 'http://www.georss.org/georss', 'media' => 'http://search.yahoo.com/mrss/' ) ),
	'removed'   => static fn( $d ) => array(),
	'changed'   => static fn( $d ) => array_merge( $d, array( 'dc' => 'http://example.test/dc', 'thr' => 'http://example.test/thr', 'atom' => '' ) ),
	'first'     => static fn( $d ) => array( 'first' => 'http://example.test/first' ) + $d,
	'reserved'  => static fn( $d ) => $d + array( 'xml' => 'http://a/', 'XML' => 'http://a/', 'xmlns' => 'http://a/', 'Xmlns' => 'http://a/', 'xmlnsx' => 'http://b/' ),
	'prefixes'  => static fn( $d ) => $d + array( '1a' => 'u', 'a b' => 'u', 'a:b' => 'u', '.a' => 'u', '-a' => 'u', '_u' => 'u', 'a.b-c_d' => 'u', "a\u{b7}b" => 'u', "\u{b7}a" => 'u', 'x-' => 'u', 'é' => 'u', "e\u{301}" => 'u', "\u{301}e" => 'u', 'Ωmega' => 'u', 'a٣' => 'u', 'ａ' => 'u', "a\xff" => 'u', 'Ⅷ' => 'u', "a\u{2160}" => 'u', "a\u{20dd}" => 'u', "a\u{903}" => 'u', "a\u{2ff0}" => 'u', "a\u{1d7d8}" => 'u', "a\u{ff10}" => 'u', 'a@b' => 'u', '' => 'u' ),
	'uris'      => static fn( $d ) => $d + array( 'a' => '', 'b' => '0', 'c' => 1, 'd' => array( 'x' ), 'e' => null, 'f' => false, 'g' => 'http://ok/', 'h' => 'a"b<c&d\'e', 'i' => '00', 'j' => ' ', 'k' => true ),
	'ints'      => static fn( $d ) => $d + array( 0 => 'u', 5 => 'v', '7' => 'w', 'ok' => 'x' ),
	'string'    => static fn( $d ) => 'xmlns:a="b"',
	'false'     => static fn( $d ) => false,
	'null'      => static fn( $d ) => null,
	'int'       => static fn( $d ) => 5,
	'defaults'  => static fn( $d ) => array_reverse( $d, true ),
	'dupe'      => static fn( $d ) => array( 'a' => 'http://one/' ) + $d + array( 'a' => 'http://two/' ),
);
foreach ( $cases as $name => $filter ) {
	foreach ( array( 'rss2', 'rss2-comments', 'rdf', 'atom', 'atom-comments' ) as $type ) {
		$answer = null;
		if ( $filter ) {
			add_filter(
				'wp_feed_namespaces',
				static function ( $defaults ) use ( $filter, &$answer ) {
					$answer = $filter( $defaults );
					return $answer;
				}
			);
		}
		ob_start();
		wp_feed_namespaces( $type );
		$printed = ob_get_clean();
		remove_all_filters( 'wp_feed_namespaces' );
		printf( "%s\t%s\t%s\n", $type, $filter ? bin2hex( serialize( $answer ) ) : '-', bin2hex( $printed ) );
	}
}
