<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for the Search block under the theme that is active
// (HYSCRIBE_THEME, reference/themes/theme.php): Ipsum's block_type_metadata
// filter turns on the block's ARIA label support, which Twenty Twenty-Five
// does not have. Lines are
//   theme<TAB>wp_unique_id() counter<TAB>hex(markup)<TAB>hex(do_blocks( markup ))
define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';
remove_filter( 'render_block', 'wp_render_elements_class_name', 10 );
remove_filter( 'render_block_data', 'wp_render_elements_support_styles', 10 );

$search  = static fn( $attrs ) => '<!-- wp:search ' . ( $attrs ? wp_json_encode( $attrs ) : '{}' ) . ' /-->';
$markups = array(
	$search( array() ),
	$search( array( 'label' => 'Search', 'buttonText' => 'Go' ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => 'Site search' ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => 'Quote " and <b>tags</b> & more', 'className' => 'is-style-outline' ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => '' ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => 7 ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => 'Overlay search', 'buttonPosition' => 'button-only', 'buttonUseIcon' => true, 'showLabel' => false ) ),
	$search( array( 'label' => 'Search', 'ariaLabel' => 'Inside', 'align' => 'wide', 'style' => array( 'border' => array( 'width' => '1px' ) ), 'anchor' => 'find' ) ),
);
$GLOBALS['post'] = null;
foreach ( $markups as $markup ) {
	$counter = (int) wp_unique_id();
	echo get_stylesheet(), "\t", $counter, "\t", bin2hex( $markup ), "\t", bin2hex( do_blocks( $markup ) ), "\n";
}
