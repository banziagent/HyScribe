<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for hyscribe-render's position support: wp_render_position_support()
// on synthetic group blocks with the theme allowing sticky but not fixed
// positions. Each line is
//   hex(name)<TAB>hex(attrs JSON)<TAB>hex(content)<TAB>hex(result)<TAB>hex(block supports CSS)
// Run through golden.sh inside the PHP WordPress oracle; nothing is written
// to the database.

require '/var/www/html/wp-load.php';

add_filter(
	'wp_theme_json_data_user',
	static function ( $theme_json ) {
		return $theme_json->update_with(
			array(
				'version'  => 3,
				'settings' => array( 'position' => array( 'sticky' => true, 'fixed' => false ) ),
			)
		);
	}
);

function position_case( $name, $attrs, $content ) {
	WP_Style_Engine_CSS_Rules_Store::remove_all_stores();
	$block  = array( 'blockName' => $name, 'attrs' => $attrs, 'innerHTML' => $content, 'innerBlocks' => array(), 'innerContent' => array( $content ) );
	$result = wp_render_position_support( $content, $block );
	$css    = wp_style_engine_get_stylesheet_from_context( 'block-supports', array( 'prettify' => false ) );
	echo bin2hex( $name ), "\t", bin2hex( wp_json_encode( (object) $attrs ) ), "\t", bin2hex( $content ), "\t", bin2hex( $result ), "\t", bin2hex( $css ), "\n";
}

$html    = '<div class="wp-block-group"><p>x</p></div>';
$cases   = array(
	array(),
	array( 'style' => array() ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => 0 ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '10px', 'left' => '1em', 'bottom' => '2px', 'right' => '3px' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'fixed', 'top' => '0px' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'absolute', 'top' => '0px' ) ) ),
	array( 'style' => array( 'position' => array( 'type' => array( 'sticky' ), 'top' => '0px' ) ) ),
	array( 'style' => array( 'position' => 'sticky' ) ),
	array( 'style' => 'x' ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ) ), 'className' => 'a' ),
	array( 'style' => array( '@mobile' => array( 'position' => array( 'type' => 'sticky', 'top' => '5px' ) ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ), '@mobile' => array( 'position' => array( 'top' => '5px' ) ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ), '@mobile' => array( 'position' => array( 'type' => 'static' ) ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ), '@tablet' => array( 'position' => array( 'type' => 'fixed' ) ), '@mobile' => array( 'position' => array( 'bottom' => '1px' ) ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ), '@mobile' => 'x', '@tablet' => array( 'position' => 'y' ) ) ),
	array( 'style' => array( '@mobile' => array( 'position' => array( 'type' => 'fixed' ) ) ) ),
	array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ), 'x' => array( 'position' => array( 'type' => 'sticky' ) ) ) ),
);
foreach ( $cases as $attrs ) {
	position_case( 'core/group', $attrs, $html );
	position_case( 'core/group', $attrs, '<div class="wp-block-group has-x" id="a"></div>' );
}
position_case( 'core/paragraph', array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ) ) ), '<p>x</p>' );
position_case( 'core/group', array( 'style' => array( 'position' => array( 'type' => 'sticky', 'top' => '0px' ) ) ), 'text only' );
