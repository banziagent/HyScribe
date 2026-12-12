<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Prints the image block's lightbox for one case of the list below, picked
// by the environment variable CASE (a number; "count" prints how many
// there are), in a process of its own as the lightbox keeps its state for
// the request. The home page is the request, with the attachments 9001 to
// 9003 inserted for the run and rolled back. A line is
//   name<TAB>mode<TAB>hex(markup)<TAB>hex(html)<TAB>hex(footer)
// where mode says which theme settings the case adds, and footer is what the footer prints of the lightbox: the script
// modules, their data and the overlay. The ids uniqid() gave are numbered
// %id1%, %id2% in the order they first appear. Nothing is written.

define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';

$GLOBALS['wp'] = new WP();
wp( '' );

$figure = static function ( $img, $class = 'wp-block-image', $caption = '' ) {
	return "<figure class=\"$class\">$img$caption</figure>";
};
$img    = static fn( $id = 9001, $alt = 'A cat', $extra = '' ) => '<img src="https://example.test/cat.jpg" alt="' . $alt . '" class="wp-image-' . $id . '"' . $extra . '/>';
$block  = static fn( $attrs, $inner ) => '<!-- wp:image ' . $attrs . ' -->' . $inner . '<!-- /wp:image -->';
$on     = '"lightbox":{"enabled":true}';
$plain  = $figure( $img() );
$gallery = static fn( $attrs, $images ) => '<!-- wp:gallery ' . $attrs . ' --><figure class="wp-block-gallery has-nested-images columns-default is-cropped">' . $images . '</figure><!-- /wp:gallery -->';
$three  = $block( '{"id":9001,' . $on . '}', $figure( $img( 9001, 'First' ) ) )
	. $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, '' ) ) )
	. $block( '{"id":9003,' . $on . '}', $figure( $img( 9003, 'Third "quoted"' ) ) );

// name, markup, mode: '' plain, 'top' for settings.lightbox.enabled, 'block' for settings.blocks.core/image.lightbox.enabled.
$cases = array(
	array( 'off', $block( '{"id":9001}', $plain ), '' ),
	array( 'on', $block( '{"id":9001,' . $on . '}', $plain ), '' ),
	array( 'on-no-id', $block( '{' . $on . '}', $figure( $img( 0, 'No id' ) ) ), '' ),
	array( 'on-no-dimensions', $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, '' ) ) ), '' ),
	array( 'on-missing', $block( '{"id":9003,' . $on . '}', $figure( $img( 9003, 'Gone' ) ) ), '' ),
	array( 'on-string-id', $block( '{"id":"9001",' . $on . '}', $plain ), '' ),
	array( 'on-bad-id', $block( '{"id":"x",' . $on . '}', $plain ), '' ),
	array( 'scale', $block( '{"id":9001,"scale":"cover",' . $on . '}', $plain ), '' ),
	array( 'styles', $block( '{"id":9001,' . $on . '}', $figure( $img( 9001, 'Styled', ' style="border-radius:5px;aspect-ratio:1"' ), 'wp-block-image has-custom-border" style="margin:1px' ) ), '' ),
	array( 'alt-quotes', $block( '{"id":9001,' . $on . '}', $figure( $img( 9001, 'It&#039;s &quot;a&quot; &lt;b&gt; &amp; c' ) ) ), '' ),
	array( 'alt-attribute', $block( '{"id":9001,' . $on . '}', $figure( '<img src="https://example.test/cat.jpg" alt class="wp-image-9001"/>' ) ), '' ),
	array( 'no-alt-attribute', $block( '{"id":9001,' . $on . '}', $figure( '<img src="https://example.test/cat.jpg" class="wp-image-9001"/>' ) ), '' ),
	array( 'caption', $block( '{"id":9001,"caption":"Words",' . $on . '}', $figure( $img(), 'wp-block-image', '<figcaption class="wp-element-caption">Words</figcaption>' ) ), '' ),
	array( 'empty-caption', $block( '{"id":9001,' . $on . '}', $figure( $img(), 'wp-block-image', '<figcaption class="wp-element-caption"></figcaption>' ) ), '' ),
	array( 'no-figure', $block( '{"id":9001,' . $on . '}', $img() ), '' ),
	array( 'two-images-in-figure', $block( '{"id":9001,' . $on . '}', $figure( $img() . $img( 9002, 'Second' ) ) ), '' ),
	array( 'link-none', $block( '{"id":9001,"linkDestination":"none",' . $on . '}', $plain ), '' ),
	array( 'link-media', $block( '{"id":9001,"linkDestination":"media",' . $on . '}', $figure( '<a href="https://example.test/cat.jpg">' . $img() . '</a>' ) ), '' ),
	array( 'link-attachment', $block( '{"id":9001,"linkDestination":"attachment",' . $on . '}', $plain ), '' ),
	array( 'link-custom', $block( '{"id":9001,"linkDestination":"custom",' . $on . '}', $plain ), '' ),
	array( 'link-number', $block( '{"id":9001,"linkDestination":0,' . $on . '}', $plain ), '' ),
	array( 'disabled', $block( '{"id":9001,"lightbox":{"enabled":false}}', $plain ), '' ),
	array( 'enabled-string', $block( '{"id":9001,"lightbox":{"enabled":"true"}}', $plain ), '' ),
	array( 'enabled-one', $block( '{"id":9001,"lightbox":{"enabled":1}}', $plain ), '' ),
	array( 'empty-settings', $block( '{"id":9001,"lightbox":{}}', $plain ), '' ),
	array( 'null-settings', $block( '{"id":9001,"lightbox":null}', $plain ), '' ),
	array( 'string-settings', $block( '{"id":9001,"lightbox":"x"}', $plain ), '' ),
	array( 'allow-editing', $block( '{"id":9001,"lightbox":{"allowEditing":true}}', $plain ), '' ),
	array( 'top-global', $block( '{"id":9001}', $plain ), 'top' ),
	array( 'top-global-off-in-block', $block( '{"id":9001,"lightbox":{"enabled":false}}', $plain ), 'top' ),
	array( 'top-global-empty-in-block', $block( '{"id":9001,"lightbox":{}}', $plain ), 'top' ),
	array( 'block-global', $block( '{"id":9001}', $plain ), 'block' ),
	array( 'block-global-link', $block( '{"id":9001,"linkDestination":"media"}', $plain ), 'block' ),
	array( 'block-global-off', $block( '{"id":9001}', $plain ), 'blockoff' ),
	array( 'both-global', $block( '{"id":9001}', $plain ), 'both' ),
	array( 'no-src', $block( '{"id":9001,' . $on . '}', '<figure class="wp-block-image"><img alt="x"/></figure>' ), '' ),
	array( 'no-img', $block( '{"id":9001,' . $on . '}', '<figure class="wp-block-image"></figure>' ), '' ),
	array( 'two-blocks', $block( '{"id":9001,' . $on . '}', $plain ) . $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, 'Two' ) ) ), '' ),
	array( 'on-then-off', $block( '{"id":9001,' . $on . '}', $plain ) . $block( '{"id":9002}', $figure( $img( 9002, 'Off' ) ) ), '' ),
	array( 'off-then-on', $block( '{"id":9002}', $figure( $img( 9002, 'Off' ) ) ) . $block( '{"id":9001,' . $on . '}', $plain ), '' ),
	array( 'on-then-empty', $block( '{"id":9001,' . $on . '}', $plain ) . $block( '{"id":9002}', '<figure class="wp-block-image"></figure>' ), '' ),
	array( 'on-then-linked', $block( '{"id":9001,' . $on . '}', $plain ) . $block( '{"id":9002,"linkDestination":"media",' . $on . '}', $figure( $img( 9002, 'Linked' ) ) ), '' ),
	array( 'in-group', '<!-- wp:group --><div class="wp-block-group">' . $block( '{"id":9001,' . $on . '}', $plain ) . '</div><!-- /wp:group -->', '' ),
	array( 'gallery', $gallery( '{"linkTo":"none"}', $three ), '' ),
	array( 'gallery-text', $gallery( '{"navigationButtonType":"text"}', $three ), '' ),
	array( 'gallery-both', $gallery( '{"navigationButtonType":"both"}', $three ), '' ),
	array( 'gallery-bad-button', $gallery( '{"navigationButtonType":"x"}', $three ), '' ),
	array( 'gallery-one', $gallery( '{}', $block( '{"id":9001,' . $on . '}', $plain ) ), '' ),
	array( 'gallery-mixed', $gallery( '{}', $block( '{"id":9001,' . $on . '}', $plain ) . $block( '{"id":9002}', $figure( $img( 9002, 'Off' ) ) ) . $block( '{"id":9001,"linkDestination":"media",' . $on . '}', $plain ) ), '' ),
	array( 'gallery-off', $gallery( '{}', $block( '{"id":9001}', $plain ) . $block( '{"id":9002}', $figure( $img( 9002, 'Off' ) ) ) ), '' ),
	array( 'gallery-top-global', $gallery( '{}', $block( '{"id":9001}', $plain ) . $block( '{"id":9002}', $figure( $img( 9002, 'Two' ) ) ) ), 'top' ),
	array( 'gallery-two', $gallery( '{"columns":2}', $block( '{"id":9001,' . $on . '}', $plain ) ) . $gallery( '{"columns":3}', $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, 'Other gallery' ) ) ) ), '' ),
	array( 'gallery-and-image', $block( '{"id":9001,' . $on . '}', $plain ) . $gallery( '{}', $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, 'In gallery' ) ) ) ), '' ),
	array( 'gallery-no-key', $gallery( '{}', $block( '{"lightbox":{"enabled":true}}', $figure( $img( 0, 'No id' ) ) ) ), '' ),
	array( 'gallery-nested', $gallery( '{}', $block( '{"id":9001,' . $on . '}', $plain ) . $gallery( '{}', $block( '{"id":9002,' . $on . '}', $figure( $img( 9002, 'Inner' ) ) ) ) ), '' ),
);

if ( 'count' === getenv( 'CASE' ) ) {
	echo count( $cases ), "\n";
	return;
}

list( $name, $markup, $mode ) = $cases[ (int) getenv( 'CASE' ) ];

global $wpdb;
$wpdb->query( 'START TRANSACTION' );
// 9001 has dimensions and sizes, 9002 only its file.
foreach ( array( 9001 => 'photo.jpg', 9002 => 'plain.jpg' ) as $id => $file ) {
	wp_insert_attachment(
		array(
			'import_id'      => $id,
			'post_title'     => "Attachment $id",
			'post_mime_type' => 'image/jpeg',
			'post_status'    => 'inherit',
			'guid'           => "http://127.0.0.1:8081/wp-content/uploads/2024/05/$file",
		),
		"2024/05/$file"
	);
}
update_post_meta(
	9001,
	'_wp_attachment_metadata',
	array(
		'width'      => 1200,
		'height'     => 800,
		'file'       => '2024/05/photo.jpg',
		'filesize'   => 123456,
		'sizes'      => array(
			'thumbnail' => array( 'file' => 'photo-150x150.jpg', 'width' => 150, 'height' => 150, 'mime-type' => 'image/jpeg' ),
			'medium'    => array( 'file' => 'photo-300x200.jpg', 'width' => 300, 'height' => 200, 'mime-type' => 'image/jpeg' ),
			'large'     => array( 'file' => 'photo-1024x683.jpg', 'width' => 1024, 'height' => 683, 'mime-type' => 'image/jpeg' ),
		),
		'image_meta' => array(),
	)
);

if ( '' !== $mode ) {
	add_filter(
		'wp_theme_json_data_user',
		static function ( $theme_json ) use ( $mode ) {
			$data = $theme_json->get_data();
			if ( in_array( $mode, array( 'top', 'both' ), true ) ) {
				$data['settings']['lightbox']['enabled'] = true;
			}
			if ( in_array( $mode, array( 'block', 'both' ), true ) ) {
				$data['settings']['blocks']['core/image']['lightbox']['enabled'] = true;
			}
			if ( 'blockoff' === $mode ) {
				$data['settings']['lightbox']['enabled']                         = true;
				$data['settings']['blocks']['core/image']['lightbox']['enabled'] = false;
			}
			return $theme_json->update_with( $data );
		}
	);
}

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

$html = do_blocks( $markup );
ob_start();
wp_script_modules()->print_enqueued_script_modules();
wp_script_modules()->print_script_module_data();
if ( has_action( 'wp_footer', 'block_core_image_print_lightbox_overlay' ) ) {
	block_core_image_print_lightbox_overlay();
}
$footer = ob_get_clean();
$wpdb->query( 'ROLLBACK' );

echo $name, "\t", $mode, "\t", bin2hex( $markup ), "\t", bin2hex( $mask( $html ) ), "\t", bin2hex( $mask( $footer ) ), "\n";
