<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for Ipsum's block bindings source `ipsum/comments-cta`, run with
// Ipsum active (HYSCRIBE_THEME=ipsum, reference/themes/theme.php), over posts
// inserted into the fixture database inside a transaction that is rolled
// back. Lines are
//   post<TAB>ID<TAB>post_type<TAB>post_status<TAB>hex(post_password)<TAB>hex(post_title)<TAB>comment_status<TAB>comment_count<TAB>post_date<TAB>post_date_gmt<TAB>hex(post_name)
//   render<TAB>global post ID<TAB>hex(markup)<TAB>hex(do_blocks( markup ))
define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';
global $wpdb;
$wpdb->query( 'START TRANSACTION' );
remove_filter( 'render_block', 'wp_render_elements_class_name', 10 );
remove_filter( 'render_block_data', 'wp_render_elements_support_styles', 10 );

$insert = static fn( $fields ) => wp_insert_post(
	$fields + array(
		'post_type'      => 'post',
		'post_status'    => 'publish',
		'post_title'     => 'Bound',
		'post_content'   => 'Body',
		'post_date'      => '2000-01-02 03:04:05',
		'comment_status' => 'open',
	)
);
$comment = static fn( $post_id, $status = '1' ) => wp_insert_comment(
	array(
		'comment_post_ID'  => $post_id,
		'comment_content'  => 'A comment',
		'comment_approved' => $status,
		'comment_author'   => 'Reader',
	)
);
$fresh   = $insert( array() );
$talked  = $insert( array( 'post_title' => 'Talked about' ) );
$comment( $talked );
$comment( $talked );
$pending = $insert( array( 'post_title' => 'Only pending' ) );
$comment( $pending, '0' );
$closed  = $insert( array( 'post_title' => 'Closed', 'comment_status' => 'closed' ) );
$closed_with = $insert( array( 'post_title' => 'Closed with comments', 'comment_status' => 'closed' ) );
$comment( $closed_with );
$marked  = $insert( array( 'post_title' => 'Say <b>"hi"</b> & <i>bye</i> \'quoted\' <script>x</script>' ) );
$comment( $marked );
$empty   = $insert( array( 'post_title' => '' ) );
$zero    = $insert( array( 'post_title' => '0' ) );
$tags    = $insert( array( 'post_title' => '<i></i>' ) );
$spaced  = $insert( array( 'post_title' => '   ' ) );
$locked  = $insert( array( 'post_title' => 'Locked', 'post_password' => 'secret' ) );
$private = $insert( array( 'post_title' => 'Secret', 'post_status' => 'private' ) );
$draft   = $insert( array( 'post_title' => 'Draft', 'post_status' => 'draft' ) );
$page    = $insert( array( 'post_type' => 'page', 'post_title' => 'A page' ) );
$comment( $page );
$texturized = $insert( array( 'post_title' => 'Dashes -- and "curly" wordpress' ) );
$long    = $insert( array( 'post_title' => 'Entities &amp; &lt;b&gt; &#8211; done' ) );
$named   = $insert( array( 'post_title' => 'Named', 'post_name' => 'named-post' ) );
$comment( $named );
clean_post_cache( $named );
$ids = array( $fresh, $talked, $pending, $closed, $closed_with, $marked, $empty, $zero, $tags, $spaced, $locked, $private, $draft, $page, $texturized, $long, $named );

$cta       = static fn( $attrs = array(), $html = '<p>Original</p>' ) => '<!-- wp:paragraph ' . wp_json_encode( array( 'metadata' => array( 'bindings' => array( 'content' => array( 'source' => 'ipsum/comments-cta' ) ) ) ) + $attrs ) . ' -->' . $html . '<!-- /wp:paragraph -->';
$renders   = array();
foreach ( $ids as $id ) {
	$renders[] = array( $id, $cta() );
}
$renders[] = array( 0, $cta() );
$renders[] = array( $talked, $cta( array( 'fontSize' => 'small', 'align' => 'center' ), '<p class="has-small-font-size has-text-align-center">Join the conversation</p>' ) );
$renders[] = array( $talked, $cta( array(), '' ) );
$renders[] = array( $talked, '<!-- wp:heading {"metadata":{"bindings":{"content":{"source":"ipsum/comments-cta"}}}} --><h3 class="wp-block-heading">H</h3><!-- /wp:heading -->' );
$renders[] = array( $talked, '<!-- wp:buttons --><div class="wp-block-buttons"><!-- wp:button {"metadata":{"bindings":{"text":{"source":"ipsum/comments-cta"}}}} --><div class="wp-block-button"><a class="wp-block-button__link wp-element-button">Old</a></div><!-- /wp:button --></div><!-- /wp:buttons -->' );
$renders[] = array( $talked, '<!-- wp:paragraph {"metadata":{"bindings":{"align":{"source":"ipsum/comments-cta"}}}} --><p>Original</p><!-- /wp:paragraph -->' );
$renders[] = array( $talked, '<!-- wp:paragraph {"metadata":{"bindings":{"content":{"source":"ipsum/comments-cta","args":{"field":"date"}}}}} --><p>Original</p><!-- /wp:paragraph -->' );
$renders[] = array( $talked, '<!-- wp:query {"queryId":1,"query":{"perPage":2,"postType":"post","inherit":false,"include":[' . $fresh . ',' . $talked . ']}} --><div class="wp-block-query"><!-- wp:post-template -->' . $cta() . '<!-- /wp:post-template --></div><!-- /wp:query -->' );
$renders[] = array( $talked, '<!-- wp:group --><div class="wp-block-group">' . $cta() . '</div><!-- /wp:group -->' );

foreach ( $ids as $id ) {
	$post = get_post( $id );
	echo 'post', "\t", $id, "\t", $post->post_type, "\t", $post->post_status, "\t", bin2hex( $post->post_password ), "\t", bin2hex( $post->post_title ), "\t", $post->comment_status, "\t", $post->comment_count, "\t", $post->post_date, "\t", $post->post_date_gmt, "\t", bin2hex( $post->post_name ), "\n";
}
foreach ( $renders as list( $id, $markup ) ) {
	$GLOBALS['post'] = $id ? get_post( $id ) : null;
	echo 'render', "\t", $id, "\t", bin2hex( $markup ), "\t", bin2hex( do_blocks( $markup ) ), "\n";
}
$GLOBALS['post'] = null;
$wpdb->query( 'ROLLBACK' );
