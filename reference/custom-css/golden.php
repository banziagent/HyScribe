<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for hyscribe-render's custom CSS support: the render_block_data
// filter wp_render_custom_css_support_styles() and the render_block filter
// wp_render_custom_css_class_name(). Each line is
//   hex(parsed block JSON)<TAB>hex(content)<TAB>hex(className after the data filter, or null)<TAB>hex(result)<TAB>hex(inline styles JSON)
// Run through golden.sh inside the PHP WordPress oracle; nothing is written
// to the database.

require '/var/www/html/wp-load.php';

function css_case( $name, $attrs, $content ) {
	wp_deregister_style( 'wp-block-custom-css' );
	$block  = array( 'blockName' => $name, 'attrs' => $attrs, 'innerBlocks' => array(), 'innerHTML' => $content, 'innerContent' => array( $content ) );
	$data   = wp_render_custom_css_support_styles( $block );
	$html   = wp_render_custom_css_class_name( $content, $data );
	$after  = wp_styles()->get_data( 'wp-block-custom-css', 'after' );
	echo bin2hex( wp_json_encode( $block ) ), "\t", bin2hex( $content ), "\t", bin2hex( wp_json_encode( $data['attrs']['className'] ?? null ) ), "\t", bin2hex( $html ), "\t", bin2hex( wp_json_encode( $after ) ), "\n";
}

$html = '<div class="wp-block-group"><p>x</p></div>';
$css  = 'color:red;';
$cases = array(
	array(),
	array( 'style' => array() ),
	array( 'style' => 'x' ),
	array( 'style' => array( 'css' => '' ) ),
	array( 'style' => array( 'css' => '   ' ) ),
	array( 'style' => array( 'css' => $css ) ),
	array( 'style' => array( 'css' => $css ), 'className' => 'a b' ),
	array( 'style' => array( 'css' => $css ), 'className' => 5 ),
	array( 'style' => array( 'css' => $css ), 'className' => 'x wp-custom-css-old y' ),
	array( 'style' => array( 'css' => 'color:red;& a{color:blue;}' ) ),
	array( 'style' => array( 'css' => '& a{color:blue;}&:hover{color:green}' ) ),
	array( 'style' => array( 'css' => 'color:red;<script>x</script>' ) ),
	array( 'style' => array( 'css' => '</b>x{color:red}' ) ),
	array( 'style' => array( 'css' => 5 ) ),
	array( 'style' => array( 'color' => array( 'text' => 'red' ) ) ),
	array( 'style' => array( ':hover' => array( 'css' => $css ) ) ),
	array( 'style' => array( 'css' => $css, ':hover' => array( 'css' => 'color:blue;' ), ':focus' => array( 'css' => 'color:green;' ) ) ),
	array( 'style' => array( '@mobile' => array( 'css' => $css ) ) ),
	array( 'style' => array( '@mobile' => array( 'css' => $css, ':hover' => array( 'css' => 'color:blue;' ) ), '@tablet' => array( 'css' => 'color:pink;& p{margin:0}' ) ) ),
	array( 'style' => array( '@mobile' => 'x', '@tablet' => array( 'css' => 5 ) ) ),
	array( 'style' => array( 'css' => $css, 'layout' => array( 'type' => 'flex' ) ) ),
);
foreach ( array( 'core/group', 'core/button', 'core/paragraph', 'core/html', 'core/missing', 'hyscribe/none' ) as $name ) {
	foreach ( $cases as $attrs ) {
		css_case( $name, $attrs, $html );
	}
}
css_case( 'core/group', array( 'style' => array( 'css' => $css ) ), 'text only' );
css_case( 'core/group', array( 'style' => array( 'css' => $css ) ), '' );
css_case( 'core/group', array( 'className' => 'wp-custom-css-abc' ), $html );
css_case( 'core/group', array( 'className' => "q\twp-custom-css-abc\nz" ), $html );
