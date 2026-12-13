<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Prints do_blocks() for galleries that take their images from
// `dynamicContent` and for `randomOrder`, over the Theme Test Data
// (HYSCRIBE_PHP_DB=wordpress_ttd reference/default-install/php.sh up), with
// the block supports stylesheet each case leaves. Lines are
//   name<TAB>post<TAB>counter<TAB>hex(markup)<TAB>hex(html)<TAB>hex(css)
// where post is the global post's ID (0 for none) and counter the last
// number wp_unique_id() gave before the case. The 13 digit ids uniqid()
// gave are numbered %id1%, %id2% in the order they first appear. The
// order a `randomOrder` gallery shows its images in is random. Nothing is
// written.

define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';

$GLOBALS['wp'] = new WP();
wp( '' );

$caption = '<figcaption class="blocks-gallery-caption wp-element-caption">Caption</figcaption>';
$source  = static function ( $args ) {
	return array( 'source' => 'core/attached-media', 'args' => $args );
};
$dynamic = static function ( $content, $attrs = array(), $inner = '' ) {
	$attrs['dynamicContent'] = $content;
	return '<!-- wp:gallery ' . wp_json_encode( $attrs ) . ' -->' . $inner . '<!-- /wp:gallery -->';
};
$image   = static function ( $id ) {
	return '<!-- wp:image {"id":' . $id . ',"sizeSlug":"large"} --><figure class="wp-block-image size-large"><img src="a' . $id . '.jpg" alt="" class="wp-image-' . $id . '"/></figure><!-- /wp:image -->';
};
$static   = static function ( $attrs ) use ( $image ) {
	return '<!-- wp:gallery ' . $attrs . ' --><figure class="wp-block-gallery has-nested-images columns-default is-cropped">' . $image( 5 ) . $image( 6 ) . $image( 7 ) . $image( 8 ) . '</figure><!-- /wp:gallery -->';
};
$cases = array();
$add   = static function ( $name, $post, $markup ) use ( &$cases ) {
	$cases[] = array( $name, $post, $markup );
};

$media = $source( array() );
foreach ( array( 501, 555, 1177, 1011, 9999, 0 ) as $post ) {
	$add( "parent-$post", $post, $dynamic( $media, array(), $caption ) );
}
$add( 'no-caption', 1177, $dynamic( $media ) );
foreach ( array( 'date', 'title', 'menu_order', 'rand', 'ID', '', 5, null, array( 'title' ) ) as $by ) {
	foreach ( array( 'asc', 'ASC', 'Asc', 'desc', 'x', '', 5, null ) as $order ) {
		$add( 'order-' . wp_json_encode( $by ) . '-' . wp_json_encode( $order ), 1177, $dynamic( $source( array( 'orderBy' => $by, 'order' => $order ) ) ) );
	}
}
$add( 'order-only-by', 1177, $dynamic( $source( array( 'orderBy' => 'title' ) ) ) );
$add( 'order-only-order', 1177, $dynamic( $source( array( 'order' => 'ASC' ) ) ) );
$add( 'title-asc-555', 555, $dynamic( $source( array( 'orderBy' => 'title', 'order' => 'ASC' ) ) ) );
$add( 'date-asc-555', 555, $dynamic( $source( array( 'orderBy' => 'date', 'order' => 'ASC' ) ) ) );
foreach ( array(
	'args-string'   => array( 'source' => 'core/attached-media', 'args' => 'x' ),
	'args-none'     => array( 'source' => 'core/attached-media' ),
	'source-true'   => array( 'source' => true ),
	'source-false'  => array( 'source' => false ),
	'source-zero'   => array( 'source' => 0 ),
	'source-other'  => array( 'source' => 'core/other' ),
	'source-case'   => array( 'source' => 'Core/Attached-Media' ),
	'source-list'   => array( 'source' => array( 'core/attached-media' ) ),
	'source-none'   => array( 'args' => array() ),
	'extra'         => array( 'source' => 'core/attached-media', 'args' => array( 'orderBy' => 'date' ), 'more' => 1 ),
) as $name => $content ) {
	$add( "content-$name", 1177, $dynamic( $content, array(), $caption ) );
}
// An empty `dynamicContent` is a static gallery.
$add( 'content-empty', 1177, '<!-- wp:gallery {"dynamicContent":{}} -->' . $caption . '<!-- /wp:gallery -->' );
$add( 'content-string', 1177, '<!-- wp:gallery {"dynamicContent":"x"} -->' . $caption . '<!-- /wp:gallery -->' );
$add( 'content-null', 1177, '<!-- wp:gallery {"dynamicContent":null} -->' . $caption . '<!-- /wp:gallery -->' );
foreach ( array(
	'size-thumbnail'  => array( 'sizeSlug' => 'thumbnail' ),
	'size-medium'     => array( 'sizeSlug' => 'medium' ),
	'size-full'       => array( 'sizeSlug' => 'full' ),
	'size-odd'        => array( 'sizeSlug' => 'a"b<c' ),
	'size-unknown'    => array( 'sizeSlug' => 'nosuchsize' ),
	'size-null'       => array( 'sizeSlug' => null ),
	'size-number'     => array( 'sizeSlug' => 5 ),
	'ratio-null'      => array( 'aspectRatio' => null ),
	'ratio-number'    => array( 'aspectRatio' => 5 ),
	'ratio'           => array( 'aspectRatio' => '16/9' ),
	'ratio-auto'      => array( 'aspectRatio' => 'auto' ),
	'ratio-zero'      => array( 'aspectRatio' => '0' ),
	'ratio-empty'     => array( 'aspectRatio' => '' ),
	'ratio-unsafe'    => array( 'aspectRatio' => '1;color:red' ),
	'ratio-url'       => array( 'aspectRatio' => 'url(x)' ),
	'ratio-viewport'  => array( 'style' => array( '@mobile' => array( 'aspectRatio' => '1/1' ) ) ),
	'link-media'      => array( 'linkTo' => 'media' ),
	'link-file'       => array( 'linkTo' => 'file' ),
	'link-attachment' => array( 'linkTo' => 'attachment' ),
	'link-post'       => array( 'linkTo' => 'post' ),
	'link-none'       => array( 'linkTo' => 'none' ),
	'link-other'      => array( 'linkTo' => 'other' ),
	'link-blank'      => array( 'linkTo' => 'media', 'linkTarget' => '_blank' ),
	'link-blank-att'  => array( 'linkTo' => 'attachment', 'linkTarget' => '_blank' ),
	'link-blank-none' => array( 'linkTo' => 'none', 'linkTarget' => '_blank' ),
	'link-self'       => array( 'linkTo' => 'media', 'linkTarget' => '_self' ),
	'link-lightbox'   => array( 'linkTo' => 'lightbox' ),
	'columns'         => array( 'columns' => 3 ),
	'columns-zero'    => array( 'columns' => 0 ),
	'columns-big'     => array( 'columns' => 12 ),
	'crop-off'        => array( 'imageCrop' => false ),
	'crop-on'         => array( 'imageCrop' => true ),
	'layout-flex'     => array( 'layout' => array( 'type' => 'flex' ) ),
	'layout-grid'     => array( 'layout' => array( 'type' => 'grid', 'minimumColumnWidth' => '8rem' ) ),
	'layout-const'    => array( 'layout' => array( 'type' => 'constrained' ) ),
	'gap'             => array( 'style' => array( 'spacing' => array( 'blockGap' => '2em' ) ) ),
	'align'           => array( 'align' => 'wide', 'className' => 'extra' ),
	'anchor'          => array( 'anchor' => 'mine' ),
	'color'           => array( 'backgroundColor' => 'contrast', 'style' => array( 'border' => array( 'width' => '2px' ) ) ),
	'button'          => array( 'navigationButtonType' => 'text', 'linkTo' => 'lightbox' ),
	'allow-resize'    => array( 'allowResize' => true ),
	'fixed-height'    => array( 'fixedHeight' => false ),
) as $name => $attrs ) {
	$add( "attr-$name", 555, $dynamic( $media, $attrs, $caption ) );
	$add( "attr1-$name", 1011, $dynamic( $media, $attrs ) );
}
foreach ( array(
	'dynamic'      => $dynamic( $media, array( 'randomOrder' => true ), $caption ),
	'dynamic-off'  => $dynamic( $media, array( 'randomOrder' => false ), $caption ),
	'dynamic-cols' => $dynamic( $media, array( 'randomOrder' => true, 'columns' => 2, 'linkTo' => 'media' ) ),
	'static'       => $static( '{"randomOrder":true}' ),
	'static-off'   => $static( '{"randomOrder":false}' ),
	'static-crop'  => $static( '{"randomOrder":true,"imageCrop":false,"columns":2}' ),
	'static-str'   => $static( '{"randomOrder":"yes"}' ),
	'static-zero'  => $static( '{"randomOrder":0}' ),
) as $name => $markup ) {
	$add( "random-$name", 555, $markup );
}
$add( 'random-one-image', 1011, $dynamic( $media, array( 'randomOrder' => true ) ) );
$add( 'random-none', 9999, $dynamic( $media, array( 'randomOrder' => true ), $caption ) );

$ids  = array();
$mask = static function ( $text ) use ( &$ids ) {
	return preg_replace_callback(
		'/(?<![0-9a-f])[0-9a-f]{13}(?![0-9a-f])/',
		static function ( $m ) use ( &$ids ) {
			if ( ! isset( $ids[ $m[0] ] ) ) {
				$ids[ $m[0] ] = '%id' . ( count( $ids ) + 1 ) . '%';
			}
			return $ids[ $m[0] ];
		},
		$text
	);
};

foreach ( $cases as list( $name, $pid, $markup ) ) {
	$ids = array();
	if ( $pid ) {
		$GLOBALS['post'] = get_post( $pid );
	} else {
		unset( $GLOBALS['post'] );
	}
	WP_Style_Engine_CSS_Rules_Store::remove_all_stores();
	$counter = (int) wp_unique_id();
	$html    = do_blocks( $markup );
	$css     = wp_style_engine_get_stylesheet_from_context( 'block-supports', array( 'prettify' => false ) );
	echo $name, "\t", $pid, "\t", $counter, "\t", bin2hex( $markup ), "\t", bin2hex( $mask( $html ) ), "\t", bin2hex( $css ), "\n";
}
