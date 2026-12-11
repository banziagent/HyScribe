<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Prints the cover block with an embedded video background, fetching its
// oEmbed data from the test site reference/url-details/serve.sh serves as
// http://pages.test:8080 (reference/cover/golden.sh serves it). Lines are
//   name<TAB>hex(markup)<TAB>hex(html)
// A URL to another host or to a private address is refused by PHP's HTTP
// API, so those cases leave the content. A relative or empty iframe source
// gets a random secret from PHP, so no case holds one. Nothing is written.

define( 'DISABLE_WP_CRON', true );
require '/var/www/html/wp-load.php';

add_filter(
	'http_request_host_is_external',
	function ( $external, $host ) {
		return $external || 'pages.test' === $host;
	},
	10,
	2
);

$p     = 'http://pages.test:8080/oembed/cover-';
$inner = '<span aria-hidden="true" class="wp-block-cover__background has-background-dim"></span><div class="wp-block-cover__inner-container"><!-- wp:paragraph --><p>Text</p><!-- /wp:paragraph --></div>';
$figure = function ( $url, $classes = 'wp-block-embed is-type-video' ) {
	return "<figure class=\"$classes\"><div class=\"wp-block-embed__wrapper\">\n$url\n</div></figure>";
};

$cases = array();
foreach ( explode( ' ', 'yt yt-params yt-noid yt-zero youtu-be yt-nocookie vimeo vimeo-bg videopress wordpress-tv unknown-query unknown-plain unknown-port arrays encoded numeric-keys empty-query userinfo mixed-case in-query path-only-host two-iframes no-iframe bare-src no-src javascript-src' ) as $name ) {
	$url     = "{$p}{$name}.html";
	$cases[] = array( $name, array( 'backgroundType' => 'embed-video', 'url' => $url ), $figure( $url ) . $inner );
}
$yt = "{$p}yt.html";
$cases = array_merge(
	$cases,
	array(
		array( 'no-figure', array( 'backgroundType' => 'embed-video', 'url' => $yt ), $inner ),
		array( 'figure-other-class', array( 'backgroundType' => 'embed-video', 'url' => $yt ), '<figure class="wp-block-embeds">x</figure>' . $inner ),
		array( 'figure-first-of-two', array( 'backgroundType' => 'embed-video', 'url' => $yt ), $figure( $yt ) . $figure( $yt ) . $inner ),
		array( 'figure-mixed-case', array( 'backgroundType' => 'embed-video', 'url' => $yt ), "<FIGURE\n CLASS='x wp-block-embed y'><p>a</p>\n</FIGURE>" . $inner ),
		array( 'figure-unclosed', array( 'backgroundType' => 'embed-video', 'url' => $yt ), '<figure class="wp-block-embed"><div>x</div>' . $inner ),
		array( 'figure-nested', array( 'backgroundType' => 'embed-video', 'url' => $yt ), '<figure class="wp-block-embed"><figure>in</figure></figure>' . $inner ),
		array( 'empty-url', array( 'backgroundType' => 'embed-video', 'url' => '' ), $figure( $yt ) . $inner ),
		array( 'zero-url', array( 'backgroundType' => 'embed-video', 'url' => '0' ), $figure( $yt ) . $inner ),
		array( 'no-url', array( 'backgroundType' => 'embed-video' ), $figure( $yt ) . $inner ),
		array( 'array-url', array( 'backgroundType' => 'embed-video', 'url' => array( $yt ) ), $figure( $yt ) . $inner ),
		array( 'number-url', array( 'backgroundType' => 'embed-video', 'url' => 5 ), $figure( $yt ) . $inner ),
		array( 'other-type', array( 'backgroundType' => 'image', 'url' => $yt ), $figure( $yt ) . $inner ),
		array( 'gone', array( 'backgroundType' => 'embed-video', 'url' => 'http://pages.test:8080/oembed/gone' ), $figure( 'x' ) . $inner ),
		array( 'unlisted-host', array( 'backgroundType' => 'embed-video', 'url' => 'http://nowhere.example/page' ), $figure( 'x' ) . $inner ),
		array( 'private-address', array( 'backgroundType' => 'embed-video', 'url' => 'http://192.168.1.10/oembed/cover-yt.html' ), $figure( 'x' ) . $inner ),
		array( 'metadata-address', array( 'backgroundType' => 'embed-video', 'url' => 'http://169.254.169.254/latest/meta-data/' ), $figure( 'x' ) . $inner ),
		array( 'not-a-url', array( 'backgroundType' => 'embed-video', 'url' => 'not a url' ), $figure( 'x' ) . $inner ),
	)
);

foreach ( $cases as list( $name, $attrs, $content ) ) {
	$markup = '<!-- wp:cover ' . wp_json_encode( $attrs ) . ' --><div class="wp-block-cover">' . $content . '</div><!-- /wp:cover -->';
	echo $name, "\t", bin2hex( $markup ), "\t", bin2hex( do_blocks( $markup ) ), "\n";
}
