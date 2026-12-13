<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Oracle for hyscribe-render's block states support:
// wp_render_block_states_support() on synthetic blocks: pseudo-class states
// (button, navigation link), viewport states with their elements and
// pseudo-classes, text clips, border and background fallbacks. Each line is
//   hex(name)<TAB>hex(attrs JSON)<TAB>hex(content)<TAB>hex(result)<TAB>hex(block supports CSS)
// Run through golden.sh inside the PHP WordPress oracle; nothing is written
// to the database.

require '/var/www/html/wp-load.php';

function states_case( $name, $attrs, $content ) {
	WP_Style_Engine_CSS_Rules_Store::remove_all_stores();
	$block  = array( 'blockName' => $name, 'attrs' => $attrs, 'innerHTML' => $content, 'innerBlocks' => array(), 'innerContent' => array( $content ) );
	$result = wp_render_block_states_support( $content, $block );
	$css    = wp_style_engine_get_stylesheet_from_context( 'block-supports', array( 'prettify' => false ) );
	echo bin2hex( $name ), "\t", bin2hex( wp_json_encode( (object) $attrs ) ), "\t", bin2hex( $content ), "\t", bin2hex( $result ), "\t", bin2hex( $css ), "\n";
}

$html = '<div class="wp-block-button"><a class="wp-block-button__link">x</a></div>';

$button = array(
	array(),
	array( 'style' => array() ),
	array( 'style' => 'x' ),
	array( 'style' => array( 'color' => array( 'text' => 'red' ) ) ),
	array( 'style' => array( ':hover' => array() ) ),
	array( 'style' => array( ':hover' => 'x' ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'text' => '#fff', 'background' => '#000' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'var:preset|color|accent-1', 'background' => 'var:preset|color|Base Two' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'background' => '#000' ), 'background' => array( 'backgroundImage' => array( 'url' => 'a.png' ) ) ) ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'background' => '#000' ), 'background' => array( 'backgroundImage' => 'url(a.png)' ) ) ) ),
	array( 'style' => array( ':focus' => array( 'border' => array( 'color' => 'red' ) ), ':active' => array( 'border' => array( 'width' => '2px' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'border' => array( 'top' => array( 'color' => 'red' ), 'left' => array( 'width' => '1px', 'style' => 'dashed' ) ) ) ) ),
	array( 'style' => array( ':hover' => array( 'border' => array( 'style' => 'dotted', 'color' => 'blue' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'border' => array( 'radius' => '4px' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'typography' => array( 'writingMode' => 'vertical-rl', 'fontSize' => 'var:preset|font-size|large', 'textAlign' => 'center' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'typography' => array( 'textAlign' => '  ' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'dimensions' => array( 'width' => '50%', 'minHeight' => '10px' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'dimensions' => array( 'aspectRatio' => '16/9' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'dimensions' => array( 'aspectRatio' => 'auto', 'height' => '3px' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'dimensions' => array( 'minHeight' => 5 ) ) ) ),
	array( 'style' => array( ':hover' => array( 'dimensions' => array( 'height' => ' ' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'spacing' => array( 'padding' => array( 'top' => 'var:preset|spacing|50', 'left' => '1em' ) ) ) ) ),
	array( 'style' => array( ':hover' => array( 'layout' => array( 'type' => 'flex' ), 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'shadow' => 'var:preset|shadow|natural' ) ) ),
	array( 'style' => array( ':hover' => array( 'unknown' => array( 'a' => 'b' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'border-box' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'padding-box', 'gradient' => 'linear-gradient(red,blue)' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'text' ), 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'bogus' ), 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 5 ), ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'content-box' ), ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'color' => array( 'gradient' => 'linear-gradient(red,blue)', 'text' => 'red' ) ) ) ),
	array( 'style' => array( '@mobile' => array( 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( '@mobile' => array() ) ),
	array( 'style' => array( '@mobile' => 'x' ) ),
	array( 'style' => array( '@mobile' => array( 'layout' => array( 'type' => 'flex' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), '@mobile' => array( 'color' => array( 'text' => 'red' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ) ) ),
	array( 'style' => array( '@mobile' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ), '@tablet' => array( ':focus' => array( 'background' => array( 'backgroundClip' => 'border-box' ) ) ) ) ),
	array( 'style' => array( '@mobile' => array( 'elements' => array( 'link' => array( 'color' => array( 'text' => 'red' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ) ) ) ) ),
	array( 'style' => array( '@tablet' => array( 'elements' => array( 'button' => array( 'color' => array( 'background' => 'red' ), ':focus' => array( 'border' => array( 'color' => 'blue' ) ) ), 'heading' => array( 'typography' => array( 'fontSize' => '2em' ) ), 'bogus' => array( 'color' => array( 'text' => 'red' ) ), 'cite' => 'x', 'textInput' => array( ':focus' => array( 'color' => array( 'text' => 'red' ) ) ), 'select' => array( 'color' => array( 'text' => 'green' ), ':hover' => array( 'color' => array( 'text' => 'pink' ) ) ) ) ) ) ),
	array( 'style' => array( '@mobile' => array( 'elements' => 'x' ) ) ),
	array( 'style' => array( '@mobile' => array( 'elements' => array( 'link' => array() ) ) ) ),
);
foreach ( $button as $attrs ) {
	states_case( 'core/button', $attrs, $html );
}
$others = array(
	array( 'style' => array( '@mobile' => array( 'color' => array( 'text' => 'red', 'background' => '#eee' ), 'spacing' => array( 'padding' => array( 'top' => '1px' ) ), 'typography' => array( 'textAlign' => 'right' ) ) ) ),
	array( 'style' => array( '@mobile' => array( 'border' => array( 'color' => 'red', 'radius' => '2px' ), 'shadow' => 'none', 'dimensions' => array( 'width' => '5px', 'aspectRatio' => '1' ) ) ) ),
	array( 'style' => array( '@tablet' => array( 'elements' => array( 'link' => array( 'color' => array( 'text' => 'red' ) ) ) ), '@mobile' => array( 'typography' => array( 'fontSize' => 'var:preset|font-size|small' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ),
);
foreach ( array( 'core/group', 'core/paragraph', 'core/image', 'core/heading', 'core/navigation-link', 'core/post-title', 'core/missing', 'hyscribe/none' ) as $name ) {
	foreach ( $others as $attrs ) {
		states_case( $name, $attrs, '<div class="wp-block-x"><a href="#">y</a></div>' );
	}
}
$link = array(
	array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'red' ) ), ':focus-visible' => array( 'border' => array( 'color' => 'red' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'typography' => array( 'fontSize' => '2em' ), 'dimensions' => array( 'width' => '4px' ), 'spacing' => array( 'margin' => array( 'top' => '1em' ) ) ) ) ),
);
foreach ( $link as $attrs ) {
	states_case( 'core/navigation-link', $attrs, '<li class="wp-block-navigation-item"><a class="wp-block-navigation-item__content">y</a></li>' );
}
states_case( 'core/button', array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ), '' );
states_case( 'core/button', array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ), 'text only' );
states_case( 'core/image', array( 'style' => array( ':hover' => array( 'border' => array( 'color' => 'red' ), 'shadow' => 'var:preset|shadow|natural', 'dimensions' => array( 'width' => '3px' ), 'filter' => array( 'duotone' => 'var:preset|duotone|x' ) ) ) ), '<figure class="wp-block-image"><img src="a"/></figure>' );
states_case( 'core/image', array( 'style' => array( '@mobile' => array( 'border' => array( 'color' => 'red', 'radius' => '1px' ), 'shadow' => 'none', 'color' => array( 'text' => 'red' ) ) ) ), '<figure class="wp-block-image"><img src="a"/></figure>' );
states_case( 'core/cover', array( 'style' => array( '@mobile' => array( 'filter' => array( 'duotone' => 'var:preset|duotone|x' ), 'color' => array( 'text' => 'red' ) ) ) ), '<div class="wp-block-cover"><img/></div>' );

// Blocks that support a background clip, a base clip of text, and the states
// that escape it, repeat it or merge into it.
$clip_attrs = array(
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'border-box' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'padding-box', 'gradient' => 'linear-gradient(red,blue)' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'text' ), 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'border-box', 'backgroundImage' => array( 'url' => 'a.png' ) ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), ':hover' => array( 'background' => array( 'backgroundClip' => 'content-box', 'backgroundImage' => '' ), 'color' => array( 'background' => 'red' ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), '@mobile' => array( 'color' => array( 'text' => 'red' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), '@mobile' => array( 'background' => array( 'backgroundImage' => array( 'url' => 'b.png' ) ), ':hover' => array( 'background' => array( 'backgroundClip' => 'border-box' ) ) ) ) ),
	array( 'style' => array( 'background' => array( 'backgroundClip' => 'text' ), '@mobile' => array( 'background' => array( 'backgroundClip' => 'border-box' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ) ) ),
	array( 'style' => array( 'color' => array( 'text' => 'red' ), 'background' => array( 'backgroundClip' => 'text' ), '@tablet' => array( 'color' => array( 'background' => 'blue' ), 'shadow' => 'none', ':hover' => array( 'color' => array( 'text' => 'green' ) ) ) ) ),
	array( 'style' => array( ':hover' => array( 'background' => array( 'backgroundClip' => 'border-box' ), 'color' => array( 'text' => 'red' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'color' => array( 'background' => 'red' ), 'typography' => array( 'textAlign' => 'right' ) ) ) ),
	array( 'style' => array( ':hover' => array( 'x' ) ) ),
	array( 'style' => array( '@mobile' => array( 'x' ) ) ),
);
foreach ( array( 'core/heading', 'core/paragraph' ) as $name ) {
	foreach ( $clip_attrs as $attrs ) {
		states_case( $name, $attrs, '<p class="x">y</p>' );
	}
}

// Blocks with selectors of their own for features, roots and ancestors.
$feature_style = array(
	'color'      => array( 'text' => 'red', 'background' => 'blue' ),
	'border'     => array( 'color' => 'green', 'radius' => '2px' ),
	'typography' => array( 'letterSpacing' => '1px', 'textDecoration' => 'underline' ),
	'spacing'    => array( 'padding' => array( 'top' => '1px' ), 'margin' => array( 'top' => '2px' ) ),
	'shadow'     => 'var:preset|shadow|natural',
	'dimensions' => array( 'width' => '5px', 'minHeight' => '9px' ),
	'filter'     => array( 'duotone' => 'var:preset|duotone|x' ),
);
$indent_style = array( 'typography' => array( 'textIndent' => '1em' ), 'color' => array( 'text' => 'red' ) );
$selector_blocks = array( 'core/avatar', 'core/button', 'core/cover', 'core/gallery', 'core/icon', 'core/image', 'core/list', 'core/list-item', 'core/media-text', 'core/navigation', 'core/navigation-link', 'core/navigation-submenu', 'core/paragraph', 'core/post-author', 'core/post-featured-image', 'core/post-navigation-link', 'core/search', 'core/site-logo', 'core/tab-list', 'core/video', 'core/accordion-heading', 'core/table', 'core/heading' );
foreach ( $selector_blocks as $name ) {
	foreach ( array( $feature_style, $indent_style ) as $style ) {
		foreach ( array( ':hover', '@mobile', ':focus' ) as $state ) {
			states_case( $name, array( 'style' => array( $state => $style ) ), '<div class="wp-block-x"><a href="#">y</a></div>' );
		}
	}
	states_case( $name, array( 'style' => array( '@mobile' => array( 'elements' => array( 'link' => array( 'color' => array( 'text' => 'red' ), ':hover' => array( 'color' => array( 'text' => 'blue' ) ) ), 'heading' => array( 'color' => array( 'text' => 'red' ) ), 'button' => array( 'color' => array( 'text' => 'red' ) ), 'caption' => array( 'color' => array( 'text' => 'red' ) ), 'cite' => array( 'color' => array( 'text' => 'red' ) ) ) ) ) ), '<div class="wp-block-x"><a href="#">y</a></div>' );
}

// States layered over a base of the same feature, preset variables of other
// lengths, and list-like elements.
foreach ( array( 'core/button', 'core/navigation-link' ) as $name ) {
	foreach ( array(
		array( 'style' => array( 'color' => array( 'text' => 'red' ), 'shadow' => 'none', '@mobile' => array( 'color' => array( 'background' => 'blue' ), 'shadow' => 'x', ':hover' => array( 'color' => array( 'text' => 'green' ) ) ) ) ),
		array( 'style' => array( 'color' => array( 'text' => 'red' ), '@mobile' => array( 'color' => 'x', ':hover' => array( 'color' => array( 'text' => 'green' ) ) ) ) ),
		array( 'style' => array( 'color' => 'x', '@mobile' => array( 'color' => array( 'text' => 'blue' ), ':hover' => array( 'color' => array( 'text' => 'green' ) ) ) ) ),
		array( 'style' => array( ':hover' => array( 'color' => array( 'text' => 'var:preset|color', 'background' => 'var:preset|color|a|b' ), 'spacing' => array( 'padding' => array( 'top' => 'var:preset|spacing' ) ) ) ) ),
		array( 'style' => array( '@mobile' => array( 'elements' => array( 'x' ) ) ) ),
	) as $attrs ) {
		states_case( $name, $attrs, '<div class="wp-block-x"><a href="#">y</a></div>' );
	}
}
