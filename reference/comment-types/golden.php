<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for which comment types WordPress 7.2's reads leave out: notes and
// reactions are excluded from the comment template, the feeds, the latest
// comments, the counts, the pending counts, the comment list and the last
// modified date. Comments of every type and status are inserted into the
// fixture inside a transaction that is rolled back, and every read is made as
// PHP makes it. Lines are
//   row<TAB>id<TAB>post<TAB>type<TAB>approved<TAB>date_gmt<TAB>parent<TAB>email<TAB>user
//   case<TAB>name<TAB>value
// where a value is comma separated IDs in the order PHP lists them, or
// counts, as crates/hyscribe-db's test reads them. Run in the PHP container
// over a fresh db.sh up:
//   docker exec -i hyscribe-default-install-php php /dev/stdin < reference/comment-types/golden.php

define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';
require_once ABSPATH . 'wp-admin/includes/comment.php';

global $wpdb;
$wpdb->query( 'START TRANSACTION' );

$email = 'held@example.test';
$rows  = array();
$id    = 1000;
$at    = strtotime( '2026-11-01 00:00:00 UTC' );
$add   = static function ( $post, $type, $approved, $parent = 0 ) use ( &$rows, &$id, &$at, $email ) {
	++$id;
	$at  += 60;
	$rows[] = array( $id, $post, $type, (string) $approved, gmdate( 'Y-m-d H:i:s', $at ), $parent, $email, 0 );
	return $id;
};
$first = 0;
foreach ( array( 1, 2 ) as $post ) {
	foreach ( array( '', 'pingback', 'note', 'reaction' ) as $type ) {
		foreach ( array( '1', '0', 'spam', 'trash' ) as $approved ) {
			$made = $add( $post, $type, $approved );
			$first = $first ? $first : $made;
		}
	}
}
// The first comment's replies of each type, the newest rows of all.
foreach ( array( '', 'pingback', 'note', 'reaction' ) as $type ) {
	$add( 1, $type, '1', $first );
}
foreach ( $rows as $row ) {
	$wpdb->insert(
		$wpdb->comments,
		array(
			'comment_ID'           => $row[0],
			'comment_post_ID'      => $row[1],
			'comment_author'       => 'Reader',
			'comment_author_email' => $row[6],
			'comment_author_url'   => '',
			'comment_author_IP'    => '',
			'comment_date'         => $row[4],
			'comment_date_gmt'     => $row[4],
			'comment_content'      => 'Text',
			'comment_approved'     => $row[3],
			'comment_type'         => $row[2],
			'comment_parent'       => $row[5],
			'user_id'              => 0,
		)
	);
	echo "row\t", implode( "\t", $row ), "\n";
}

$ids  = static fn( $found ) => implode( ',', array_map( 'intval', $found ) );
$case = static function ( $name, $value ) {
	echo "case\t$name\t$value\n";
};
$read_feed = static function ( $query ) {
	wp_cache_flush();
	$_SERVER['REQUEST_URI'] = '/?' . http_build_query( $query );
	$GLOBALS['wp'] = new WP();
	$GLOBALS['wp']->main( $query );
	return $GLOBALS['wp_query']->comments;
};

wp_cache_flush();
$pending = get_pending_comments_num( array( 1, 2 ) );
$case( 'pending-of', $pending[1] . ',' . $pending[2] );
$case( 'pending-1', (string) get_pending_comments_num( 1 ) );
$case( 'pending-2', (string) get_pending_comments_num( 2 ) );

$case(
	'comments-1',
	$ids(
		get_comments(
			array(
				'orderby' => 'comment_date_gmt',
				'order'   => 'ASC',
				'status'  => 'approve',
				'post_id' => 1,
				'fields'  => 'ids',
			)
		)
	)
);
$case(
	'held-1',
	$ids(
		get_comments(
			array(
				'orderby'      => 'comment_date_gmt',
				'order'        => 'ASC',
				'status'       => 'hold',
				'post_id'      => 1,
				'author_email' => $email,
				'fields'       => 'ids',
			)
		)
	)
);
$case(
	'recent',
	$ids(
		get_comments(
			array(
				'status'      => 'approve',
				'orderby'     => 'comment_date_gmt',
				'post_status' => 'publish',
				'number'      => 100,
				'fields'      => 'ids',
			)
		)
	)
);
$case( 'feed-all', $ids( wp_list_pluck( $read_feed( array( 'feed' => 'comments-rss2' ) ), 'comment_ID' ) ) );
$case( 'feed-search', $ids( wp_list_pluck( $read_feed( array( 's' => 'hello', 'feed' => 'comments-rss2' ) ), 'comment_ID' ) ) );
$case( 'feed-category', $ids( wp_list_pluck( $read_feed( array( 'cat' => 1, 'feed' => 'comments-rss2' ) ), 'comment_ID' ) ) );

wp_cache_flush();
$counts = wp_count_comments( 0 );
$case( 'count-0', implode( ',', array( $counts->approved, $counts->moderated, $counts->spam, $counts->trash ) ) );
wp_cache_flush();
$counts = wp_count_comments( 1 );
$case( 'count-1', implode( ',', array( $counts->approved, $counts->moderated, $counts->spam, $counts->trash ) ) );
wp_cache_flush();
$case( 'count-all-0', implode( ',', array_values( get_comment_count( 0 ) ) ) );
wp_cache_flush();
$case( 'count-all-1', implode( ',', array_values( get_comment_count( 1 ) ) ) );

$list = static function ( $args ) use ( $ids ) {
	return $ids(
		get_comments(
			$args + array(
				'orderby'       => 'comment_date_gmt',
				'order'         => 'DESC',
				'type__not_in'  => array( 'note', 'reaction' ),
				'status'        => 'all',
				'fields'        => 'ids',
				'update_comment_meta_cache' => false,
			)
		)
	);
};
$case( 'list-all', $list( array() ) );
$case( 'list-post-1', $list( array( 'post_id' => 1 ) ) );
$case( 'list-pingback', $list( array( 'type' => 'pingback' ) ) );
$case( 'list-count', (string) get_comments( array( 'type__not_in' => array( 'note', 'reaction' ), 'status' => 'all', 'count' => true ) ) );

wp_cache_flush();
$case( 'last-modified', get_lastcommentmodified( 'gmt' ) );
$case(
	'children',
	$ids(
		get_comments(
			array(
				'parent__in' => array( $first, 1002 ),
				'status'     => 'any',
				'orderby'    => 'none',
				'fields'     => 'ids',
			)
		)
	)
);

$wpdb->query( 'ROLLBACK' );
