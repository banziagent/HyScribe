<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Prints wp_kses() in the HTML API mode and the legacy mode. Lines are
//   host<TAB>hex(upload host)
//   list<TAB>name<TAB>hex(wp_json_encode(allowed html))
//   kses<TAB>html-api|legacy<TAB>context or list name<TAB>hex(input)<TAB>hex(output)
//   blocks<TAB>hex(input)<TAB>hex(serialize_blocks(parse_blocks(input)))
//   switch<TAB>hex(wp_json_encode(answer))<TAB>hex(input)<TAB>hex(wp_kses_post(input))
// The blocks lines show where the legacy parser's output follows the block
// parser's. The switch lines are wp_kses_post() with a callback on
// wp_kses_force_legacy_parser at 20 giving back the answer: wp_kses() reads
// it for PHP's truthiness, whatever its type.
// Read only: nothing is written to the database.

require '/var/www/html/wp-load.php';

$upload = wp_parse_url( wp_upload_dir( null, false )['url'] );
$host   = $upload['host'] . ( isset( $upload['port'] ) ? ':' . $upload['port'] : '' );
echo "host\t", bin2hex( $host ), "\n";

// A list exercising what the core lists leave out: special atomic elements,
// templates, foreign content, required attributes, value limits, `data-*`,
// and specs that are true, false, '' or null.
$custom = array(
	'p'              => array( 'class' => true, 'title' => true, 'style' => true, 'data-*' => true ),
	'a'              => array(
		'href'               => true,
		'title'              => true,
		'rel'                => array( 'values' => array( 'nofollow', 'ugc' ) ),
		'download'           => array( 'valueless' => 'y' ),
		'data-wp-bind--href' => true,
	),
	'img'            => array( 'src' => array( 'required' => true ), 'alt' => true, 'srcset' => true ),
	'pre'            => array( 'class' => true ),
	'listing'        => array(),
	'textarea'       => array( 'name' => true ),
	'title'          => array(),
	'script'         => array( 'type' => true, 'language' => true, 'src' => true ),
	'style'          => array( 'media' => true ),
	'iframe'         => array( 'src' => true ),
	'xmp'            => array(),
	'noembed'        => array(),
	'noframes'       => array(),
	'template'       => array( 'id' => true ),
	'svg'            => array( 'viewbox' => true, 'xmlns' => true, 'width' => true ),
	'circle'         => array( 'r' => true, 'cx' => true ),
	'g'              => array( 'id' => true ),
	'desc'           => array(),
	'foreignobject'  => array(),
	'math'           => array( 'display' => true ),
	'mi'             => array(),
	'mo'             => array(),
	'mn'             => array(),
	'mtext'          => array(),
	'annotation-xml' => array( 'encoding' => true ),
	'semantics'      => array(),
	'mglyph'         => array(),
	'col'            => array( 'span' => true ),
	'colgroup'       => array(),
	'table'          => array(),
	'tr'             => array(),
	'td'             => array( 'colspan' => true ),
	'b'              => array(),
	'i'              => array(),
	'span'           => array( 'class' => true, 'title' => '', 'lang' => null, 'dir' => false ),
	'div'            => array( 'id' => true, 'hidden' => array( 'valueless' => 'y' ), 'lang' => array( 'required' => true ) ),
	'br'             => array(),
	'hr'             => array(),
	'font'           => array( 'color' => true ),
	'input'          => array( 'type' => true, 'value' => true, 'data-*' => '' ),
	'object'         => array(
		'data' => array( 'value_callback' => '_wp_kses_allow_pdf_objects' ),
		'type' => array( 'values' => array( 'application/pdf' ) ),
	),
	'blockquote'     => array( 'cite' => true ),
	'frameset'       => array(),
	'plaintext'      => array(),
	'noscript'       => array(),
	'u'              => true,
);
// Foreign content whose outer element is not allowed, and no templates.
$custom2 = array(
	'p'      => array(),
	'b'      => array(),
	'circle' => array( 'r' => true ),
	'mi'     => array(),
	'math'   => array(),
	'pre'    => array(),
	'col'    => array(),
	'script' => array(),
);
$lists = array( 'custom' => $custom, 'custom2' => $custom2 );
foreach ( $lists as $name => $list ) {
	echo "list\t$name\t", bin2hex( wp_json_encode( $list ) ), "\n";
}

$post_inputs = array();
$theme       = get_theme_root() . '/twentytwentyfive';
foreach ( array_merge( glob( "$theme/templates/*.html" ), glob( "$theme/parts/*.html" ), glob( "$theme/patterns/*.php" ) ) as $file ) {
	$post_inputs[] = file_get_contents( $file );
}
foreach ( get_posts( array( 'post_type' => 'any', 'post_status' => 'any', 'numberposts' => -1 ) ) as $post ) {
	$post_inputs[] = $post->post_content;
}

$pdf     = "http://$host/wp-content/uploads/a.pdf";
$targets = array(
	'',
	'plain text',
	'<script>alert(1)</script>',
	'<img src=x onerror=alert(1)>',
	'<a href="javascript:alert(1)">x</a>',
	'<a href="jav&#x09;ascript:alert(1)">x</a>',
	'<a href="JaVaScRiPt:alert(1)">x</a>',
	'<a href="http://example.com/?a=1&b=2" title="t">x</a>',
	'<a href=http://example.com/?a=1&amp;b=2&copy=3>x</a>',
	"<a href='/x' title='a\"b'>x</a>",
	'<a title="a&quot;b" href = "x">y</a>',
	'<a title = x>y</a>',
	'<a title="x" title="y" TITLE="z">y</a>',
	'<a title="&middot=x &middot &amp &#X41 &#x00041; &#0065; &#x41; &#65; &#xfffd; &#65533; &#0; &#xD800; &#x110000;">x</a>',
	'&middot=x &middot &amp &#X41 &#x00041; &#0065; &#x41; &#65; &#xfffd; &#65533; &#0; &#xD800; &#x110000; &#xFFFD &#xfFfD; &#xFF; &#X0; &bogus; &;',
	'a & b && c &amp;amp; &#x26; &lt;script&gt;',
	'<p title="&notin &notit; &notin; &not">&notin &notit; &not</p>',
	'<p title="x &am">&am</p>',
	'<p title="x &amp">y</p>',
	'<p title="&#x41">y</p>',
	'<p title="&#65">y</p>',
	"<p title=\"a\r\nb\rc\x00d\">x\r\ny\rz\x00</p>",
	"<p title=\"[x]\" class=\"<y>\">t</p>",
	'<p style="color: red">x</p>',
	'<p style="COLOR: RED; width: calc(100% - 2px)">x</p>',
	'<p style="behavior:url(x); color: blue">x</p>',
	'<p style="background:url(javascript:alert(1))">x</p>',
	'<p style="">x</p>',
	'<p style>x</p>',
	'<p style="x:&quot;y&quot;">x</p>',
	'<p style="background-clip: text; -webkit-background-clip: text; -webkit-text-fill-color: transparent; text-shadow: 1px 1px red">x</p>',
	'<p style="anchor-name: --a; anchor-scope: all; position-anchor: --a; position-area: top; position-try: flip-block; position-try-fallbacks: none; position-try-order: normal; position-visibility: always">x</p>',
	"<object data=\"$pdf\" type=\"application/pdf\"></object>",
	"<object data=\"$pdf\" type=\"APPLICATION/PDF\"></object>",
	'<object type="application/pdf" data="http://evil.example/a.pdf"></object>',
	'<a download>x</a>',
	'<a download="y">x</a>',
	'<a download="">x</a>',
	'<a rel="NOFOLLOW">x</a><a rel="nofollow x">y</a>',
	'<p data-foo="1" data-Bar="2" data-="3" data-x.y="4" data-a_b-c="5">x</p>',
	'<input type="text" data-x="1" value=\'a"b\'>',
	'<span title="t" lang="en" dir="rtl" class="c">x</span>',
	'<img alt="a"><img src="x.png" alt="b"><img src alt="c"><img SRC="javascript:x">',
	'<div id="a">x</div><div lang="en" hidden>y</div><div lang hidden="hidden">z</div>',
	'<!-- comment -->',
	'<!-- a -- b --->',
	'<!--->',
	'<!-->',
	'<!---->',
	'<!-- <script>x</script> -->',
	'<!-- x --!>after',
	"<!-- line\nbreak -->",
	'<!-- unterminated',
	'<!-- wp:paragraph -->',
	'<!-- /wp:paragraph -->',
	'<!-- wp:paragraph --><p>x</p><!-- /wp:paragraph -->',
	'<!-- wp:paragraph --><p>x</p>',
	'<!-- wp:paragraph --><!-- wp:group --><p>x</p><!-- /wp:paragraph -->',
	'<!--wp:paragraph--><p>x</p><!--/wp:paragraph-->',
	'<!--   wp:core/paragraph   {"a":1}   /-->',
	'<!-- wp:my-plugin/block {"a":"<b>x</b>","b":[1,{"c":"<script>"}]} /-->',
	'<!-- /wp:paragraph {"a":1} /-->',
	'<!-- wp:paragraph {"a":1} --!>',
	'<!-- wp:paragraph {} -->x<!-- /wp:paragraph -->',
	'<!-- wp:paragraph {"a":1}-->',
	'<!-- wp:paragraph {"a":1} x -->',
	'<!-- wp:Paragraph -->',
	'<!-- wp:a/B -->',
	'<!-- wp:a/ -->',
	'<!-- wp:a/b/c -->',
	"<!-- wp:p {\"a\":\"\xff\xe2\x82\"} /-->",
	'<!-- wp:p {"a":"é 😀"} /-->',
	'<!-- wp:p {"a":"\ud800"} /-->',
	'<!-- wp:p [1,2] /-->',
	'<!-- wp:p {"a":"<!-- wp:q {\"b\":\"<script>\"} /-->"} /-->',
	'<!-- wp:paragraph {"content":"<script>x</script>"} --><p>x</p><!-- /wp:paragraph -->',
	'<!-- wp:template-part {"tagName":"script","slug":"x"} /-->',
	'<!-- wp:template-part {"tagName":"header","slug":"x"} /-->',
	'<!-- wp:core/template-part {"inner":{"tagName":"script"}} /-->',
	'<!-- wp:core/group {"a<b>":"c","n":[1,"<i>",{"x":"<img src=x onerror=1>"}],"f":1.5,"t":true,"z":null} --><div>a</div><!-- /wp:core/group -->',
	'<!-- wp:group {"<x>":"1","":"2","5":"3"} /-->',
	'<!-- wp:x {"big":1e400} /-->',
	'<!-- wp:x {"bad" /-->',
	'<!DOCTYPE html>x',
	'<![CDATA[x<y]]>',
	'<svg><![CDATA[x<y&z>]]></svg>',
	'<?php echo 1; ?>',
	'<?xml version="1.0"?>x',
	'</>',
	'</ x>',
	'</3>',
	'</3 <x>',
	'</#>',
	'a < b',
	'a > b',
	"a <\n",
	'<<a>>',
	'<a <b>',
	'<A HREF="http://example.com" TITLE="T">z</A>',
	'<br/>',
	'<br />',
	'</br>',
	'</p>',
	'<p/class="x">y</p>',
	'<p class="x',
	"x\x00y\\0z\x07\x0b\x0c\x1f\x7f",
	"<a\x00 href=x>y</a>",
	"<p>\xff</p>",
	"<p title=\"\xff\">x</p>",
	'<custom-element>x</custom-element>',
	"<pre>\nx</pre>",
	"<pre>\n\nx</pre>",
	"<pre>&#10;x</pre>",
	"<pre>&#x0a;&#10;x</pre>",
	"<pre>\r\nx</pre>",
	"<pre><b></b>\nx</pre>",
	"<pre><foo></foo>\nx</pre>",
	"<pre class=\"x\" title=\"y\">\n\nx</pre>",
	"<listing>\n\nx</listing>",
	"<pre>x</pre>\n\ny",
	"<pre><plaintext>\nx</pre>",
	"<pre>\n<plaintext>\nx",
	'<plaintext>a<b>&amp;</b>' . "\r\n\x00",
	'<p>x<plaintext>y</plaintext>z',
	'<template><plaintext>x</template>',
	'<noscript><p>x</p></noscript>y',
	'</noscript>x',
	'<frameset><p>x</p></frameset>',
	'<svg><noscript>x</noscript></svg>',
	'<textarea name="a">a<b>&amp;</textarea>',
	"<textarea>\nx\r\ny\x00</textarea>",
	'<title>a<b>&copy</title>',
	'<textarea>unclosed',
	'<iframe src="x">a<b></iframe>',
	'<xmp>a<b>c</xmp>',
	'<noembed><b>x</b></noembed>',
	'<noframes><b>x</b></noframes>',
	'<script>var a = "<script>";</script>',
	'<script>if (a < b) {}</script>',
	'<script type="text/plain"><!--<script>--></script>',
	'<script type="text/plain">x</script>',
	'<script type="module"></script ><SCRIPT>x</SCRIPT>',
	'<script type="importmap">{"a":"</script"}</script>',
	'<script language="vbscript">x</script>',
	'<script language="">x</script>',
	'<script type="">x</script>',
	'<script type=" TEXT/JAVASCRIPT ">x</script>',
	'<script><!-- wp:p --></script>',
	'<script><!-- <script> --></script>x</script>',
	'<style>p{color:red}</style>',
	'<style media="x">a</style>b</style>',
	'<style><!-- wp:p /--></style>',
	'<template><p>x</p></template>',
	'<template><template><p>x</p></template>',
	'<template><col><script>x</script></template><script>y</script>',
	'<template><col><textarea><b>x</b></textarea></template>',
	'<template><meta><col><style>a</style></template>',
	'<template><p><col><style>a</style></template>',
	'<template><svg><col/></svg><title>x</title></template>',
	'<template>',
	'<table><col span="2"></table>',
	'<svg><circle r="1"/></svg>',
	'<svg viewBox="0 0 1 1"><circle r="1" cx="2"></circle><g id="x"/></svg>',
	'<svg><circle r="1"></svg>',
	'<svg><circle r="1"/></g></svg>',
	'<svg><p>x</p></svg>after',
	'<svg><b>x</b></svg>',
	'<svg><font color="red">x</font></svg>',
	'<svg><font>x</font></svg>',
	'<svg></p></svg>',
	'<svg></br></svg>',
	'<svg><desc><b>x</b></desc></svg>',
	'<svg><desc>x</desc><circle/></svg>',
	'<svg><foreignObject><p>x</p></foreignObject></svg>',
	'<svg><foreignObject></foreignObject><circle/></svg>',
	'<svg><title><circle/></title></svg>',
	'<svg/><p>x</p>',
	'<svg><svg></svg></svg>',
	'<svg>a&amp;b&lt;' . "\x00" . '</svg>',
	'<p>a<svg><circle r="1"/>b',
	'<!-- wp:group --><svg><!-- /wp:group --><circle/><p>x</p>',
	'<!-- wp:group --><svg><!-- /wp:group --></svg>',
	'<svg><!-- wp:group --><p>',
	'<math><mi>x</mi></math>',
	'<math display="block"><mi>x</mi><mo>+</mo><mn>1</mn></math>',
	'<math><mi><b>x</b></mi></math>',
	'<math><mi><mglyph/></mi></math>',
	'<math><mi><mglyph></mglyph></mi></math>',
	'<math><mtext>x<malignmark/></mtext></math>',
	'<math><semantics><annotation-xml encoding="text/html"><p>x</p></annotation-xml></semantics></math>',
	'<math><semantics><annotation-xml encoding="TEXT/HTML">x</annotation-xml></semantics></math>',
	'<math><semantics><annotation-xml><svg></svg></annotation-xml></semantics></math>',
	'<math><annotation-xml/><svg></svg></math>',
	'<math><svg></svg></math>',
	'<math><mi>x</mi>',
	'<math></mi></math>',
	'<math><![CDATA[x]]></math>',
	'<p><b>x</p></b>',
	'<font color="red">x</font><u>y</u>',
	'<td colspan="2">x</td>',
	'<p class="a" class="b">x</p>',
	'<p unknown="1" class="c">x</p>',
	'<a href="/x" download data-wp-bind--href="state.h" data-wp-bind--download="state.d">x</a>',
	'<p data-wp-bind--style="state.s" data-wp-bind--hidden="state.h">x</p>',
	"<object data=\"$pdf\" type=\"application/pdf\" data-wp-bind--data=\"state.u\" data-wp-bind--type=\"state.t\" data-wp-bind--class=\"state.c\"></object>",
	'<p "x=y" x"y=z \'a=b c<d=e>t</p>',
	'<p =x>y</p>',
	'<p 1="2">x</p>',
	'<a href="&#106;avascript:alert(1)">x</a>',
	'<a href="http&#58;//example.com">x</a>',
	'<blockquote cite="javascript:x">q</blockquote>',
	// Rarer paths: integration points, empty and undecodable first
	// characters, rewritten attribute values, script and style text, and
	// block delimiters cut short.
	'<math><semantics><annotation-xml encoding="APPLICATION/XHTML+XML"><p>x</p></annotation-xml></semantics></math>',
	'<math><semantics><annotation-xml encoding="text/html"><svg></svg></annotation-xml><mi>x</mi></semantics></math>',
	'<math><semantics><annotation-xml><mi>x</mi></annotation-xml></semantics></math>',
	'<math><annotation-xml encoding="text/html"></annotation-xml></math>',
	'<textarea>&zzz' . "\n" . 'x</textarea><textarea></textarea>',
	'<listing>&' . "\n" . 'x</listing><pre>&#10;x</pre>',
	'<p title="&#13;&apos;&lt;&gt;&#91;&#93;&quot;&amp;x">x</p>',
	'<a href="http://example.com/?a=[1]&#39;&lt;&#13;">x</a>',
	'<p title=\'a"b\' class="&#x5B;c&#x5D;">x</p>',
	'<script type>x</script><script language>y</script>',
	'<script type="text/javascript">a = "<SCRIPT ";</script>',
	'<script type="text/javascript">a = "<scriptx <script/";</script>',
	'<script type="text/plain">a <script b</script>',
	'<script type="text/plain">a <scriptx</script>',
	'<script type="text/plain" language>a</script>',
	'<style>a</stylex b</STYLEY</style>',
	'<!--',
	'<!-- ',
	'<!-- w',
	'<!-- wp',
	'<!-- wp:',
	'<!-- wp:a',
	'<!-- wp:a/',
	'<!-- wp:a/b',
	'<!-- wp:a ',
	'<!-- wp:a {',
	'<!-- wp:a {} -',
	'<!-- wp:A -->x',
	'<!-- wp:a/B -->x',
	'<!-- wp:a/b-->x',
	'<!-- wp:a --!>x',
	'<!-- wp:a {"b":1} --!> x -->y',
	'<!-- x --!>y',
	'<!-- wp:a -- x -->y<!-- /wp:a -->',
	'<!---->x<!--->y<!-- a --- >-->z',
	'<!-- a -- b --!x -->y',
	'<!--a--->x<!--a-' . "\n" . '-->y',
	'<!-- wp:a {"b":"\xE2\x82a"} /-->',
	'<!-- wp:a [1] /-->',
	'<!-- /wp:a {"b":1} -->',
	'<!--a--->',
	'x<!--a-',
	'<!--a>-',
	'<!--a>-' . "\n",
	'x<!--a>-' . "\n" . 'y',
	'x<!--a--',
	'<style>a<!--x --</style>',
	'<style>a<!--x -</style>',
	'<!--a---->x',
	'<a href="javascript:a\'&lt;b&gt;[c]&#13;d&quot;">x</a>',
	'<a href="javascript:[a]" title="&#13;">x</a>',
	'<p style="color: red; behavior: x\'<>[]&#13;">x</p>',
	// Mutation probes: escaped script text, annotation-xml closed by its
	// flag, blocks opened next to foreign content, references at a span's end.
	'<script type="text/plain"><!--<script>x</script>--></script>',
	'<script type="text/plain"><!--<script>x</SCRIPT/>--></script>y',
	'<script><!--<script>a</script>b</script >--></script>',
	'<script>a<!--<script></SCRIPT\t--></script>',
	'<script type="text/javascript">x <sCript <scripty </scriptz</script>',
	'<script language="">x</script><script type="" language="vbscript">y</script>',
	'<script type="text/plain" language="">x</script>',
	'<script language="javascript">x</script><script language="JavaScript1.5">y</script>',
	'<style>a</style</style><style></STYLE </style>',
	'<math><annotation-xml encoding="text/html"/><mi>x</mi></math>',
	'<math><annotation-xml encoding="text/html"/><p>x</p></math>',
	'<math><annotation-xml/><svg><g></g></svg></math>',
	'<math><annotation-xml encoding="text/html"><svg></svg></annotation-xml><svg></svg></math>',
	'<math><annotation-xml><annotation-xml encoding="text/html"></annotation-xml><svg></svg></annotation-xml></math>',
	'<math><mi/><b>x</b></math>',
	'<math><mtext/><b>x</b></math>',
	'<math><mtext><mglyph/><b>x</b></mtext></math>',
	'<svg><desc/><b>x</b></svg>',
	'<svg><foreignObject/><p>x</p></svg>',
	'<svg><title></title><p>x</p></svg>',
	'<svg><desc><p>x</p></desc><g></svg>',
	'<svg><desc></p></desc></svg>',
	'<svg><foreignObject></foreignObject><g/></svg><p>y</p>',
	'<math><mi></mi><b>x</b></math>',
	'<!-- wp:a --><svg><g><!-- /wp:a --></g></svg>',
	'<!-- wp:a --><svg><!-- wp:b --><g>',
	'<!-- wp:a --><svg><g>',
	'<p><!-- wp:a --><svg><!-- /wp:a --><!-- /wp:b --></svg></p>',
	'<!-- wp:a --><!-- wp:b --><math><mi><!-- /wp:b -->x</mi></math>',
	'<!-- wp:a {"b":"<i>x</i>","c":{"d":"<script>y</script>"}} /-->',
	'<!-- wp:a {} /--><!-- wp:a {"b":[]} /-->',
	'<p title="a&amp" lang="b&#x41" class="&notin;&not &am">x</p>',
	'<p title="&#x0041;&#X41;&#065;&#x00;&#xD800;&#xfffd;&#65533;&#0065533;">x</p>',
	'<p title="&amp;&amp;&lt;&#38;&#x26;x&amp">&amp;&amp;&#38;&#x26;&#X26;&#0038;&amp</p>',
	'<p title=a&amp;b lang=&not>x&not</p>',
	'<p title = "x" lang	=	\'y\' class="z"class=w>x</p>',
	'<p title="x" title="y">x</p><p TITLE="X">y</p>',
	'a&#x41;b&#65;c&#x0041;d&#X41;e&#x41f&#xfffd;g&#xFFFD;&#65533;&#x0FFFD;',
	'&#x110000;&#xD800;&#0;&#x80;&#128;&#x9F;',
	'&ampx &amp;x &AMP; &Amp; &lt &LT &gt; &quot &QUOT;',
	'<math><mi>a' . "\0" . 'b</mi></math><svg><desc>c' . "\0" . 'd</desc></svg>e' . "\0" . 'f',
	'<math><mi></mi>a' . "\0" . 'b</math><svg><desc></desc>c' . "\0" . 'd</svg>',
	'<script type=""><!--<script>x</script>--></script>',
	'<script language=""><!--<script>x</script>--></script>',
	'<script language="vbscript"><!--<script>x</script>--></script>',
	'<script type="text/plain" language=""><!--<script>x</script>--></script>',
	'<p title ="a&#39;b" lang= "c&#39;d" class	=  \'e&#34;f\'>x</p>',
	'<math><annotation-xml></annotation-xml><svg></svg></math>',
	'<math><annotation-xml><mi></mi><svg></svg></annotation-xml></math>',
	'<math><annotation-xml><mi/><svg></svg></annotation-xml></math>',
	'<math><mi></mi><annotation-xml><svg></svg></annotation-xml></math>',
	'<math><annotation-xml></annotation-xml><annotation-xml><svg></svg></annotation-xml></math>',
	'<svg><annotation-xml></annotation-xml></svg><math><svg></svg></math>',
	'<svg><!-- wp:b --><!-- /wp:b --><g>',
	'<!-- wp:a --><svg><!-- /wp:a --><!-- wp:b --><!-- /wp:b --><g>',
	'<!-- wp:a --><!-- wp:c --><svg><!-- /wp:c --><!-- wp:b --><g>',
	// The same inside special text, where the scan meets the end of the text.
	'<style>a<!--</style>',
	'<style>a<!-- </style>',
	'<style>a<!-- w</style>',
	'<style>a<!-- wp</style>',
	'<style>a<!-- wp:</style>',
	'<style>a<!-- wp:a</style>',
	'<style>a<!-- wp:a/</style>',
	'<style>a<!-- wp:a/b</style>',
	'<style>a<!-- wp:a </style>',
	'<style>a<!-- wp:a {</style>',
	'<style>a<!-- wp:a {} -</style>',
	'<style>a<!-- wp:a {} --!></style>',
	'<style>a<!-- wp:a {} --!> --></style>',
	'<style>a<!-- wp:a -- x --></style>',
	'<style>a<!-- wp:A --></style>',
	'<style>a<!-- wp:a/B --></style>',
	'<style>a<!-- wp:a--></style>',
	'<style>a<!-- x -- y</style>',
	'<style>a<!--x--></style>',
	'<style>a<!-- wx</style>',
	'<style>a<!-- wpx</style>',
	'<div class="notice"><p>x <a href="http://e.test/u?a=1&#038;b=2">y</a>.</p></div>',
	'<a href="http://e.test/u?a=1&amp;b=2&#38;c=3&#x26;d">y</a>',
	'<a href="mailto:a@b.test?subject=x&amp">m</a> <a href="mailto:a@b.test?a=1&ampb=2">n</a>',
	'<p>a<br>b<br />c<br/>d</p>',
	'<p>a<script>alert(1)</script>after</p>tail',
);

$fragments = array( '<p>', '</p>', '<b>', '</b>', '<svg>', '</svg>', '<math>', '</math>', '<mi>', '</mi>', '<circle/>', '<desc>', '<foreignObject>', '<annotation-xml encoding="text/html">', '<template>', '</template>', '<col>', '<script>', '</script>', '<style>', '</style>', '<textarea>', '</textarea>', '<title>', '<xmp>', '<iframe>', '<pre>', '</pre>', '<plaintext>', '<noscript>', '<frameset>', "\n", "\r\n", '&amp', '&#x41;', '&#0;', '&notin', '&', '<!-- wp:p {"a":"<b>"} -->', '<!-- wp:p -->', '<!-- /wp:p -->', '<!-- x -->', '<![CDATA[x]]>', '<?x?>', '</3>', '<a href="javascript:x">', '<a title=x>', '<img src=x>', '<img>', '<div lang=en>', '<font color=red>', '<br/>', '</br>', '"', "'", '<', '>', '/', '=', ' ', "\x00", "\x07", 'x', 'é', "\xff", '<span title=t>' );
mt_srand( 72 );
$random = array();
for ( $i = 0; $i < 2500; $i++ ) {
	$input = '';
	$count = mt_rand( 1, 16 );
	for ( $j = 0; $j < $count; $j++ ) {
		$input .= $fragments[ mt_rand( 0, count( $fragments ) - 1 ) ];
	}
	$random[] = $input;
}

$runs = array(
	'post'                 => array_merge( $post_inputs, $targets, array_slice( $random, 0, 1000 ) ),
	'custom'               => array_merge( $targets, $random ),
	'custom2'              => array_merge( $targets, array_slice( $random, 0, 500 ) ),
	'data'                 => $targets,
	'pre_comment_content'  => $targets,
	'pre_user_description' => $targets,
	'strip'                => $targets,
);

$distinct = array();
foreach ( $runs as $inputs ) {
	foreach ( $inputs as $input ) {
		$distinct[ $input ] = true;
	}
}
foreach ( array_keys( $distinct ) as $input ) {
	$input = (string) $input;
	echo "blocks\t", bin2hex( $input ), "\t", bin2hex( serialize_blocks( parse_blocks( $input ) ) ), "\n";
}

$force_legacy = static function () {
	return true;
};
foreach ( array( 'html-api', 'legacy' ) as $mode ) {
	if ( 'legacy' === $mode ) {
		add_filter( 'wp_kses_force_legacy_parser', $force_legacy );
	}
	foreach ( $runs as $context => $inputs ) {
		$allowed = $lists[ $context ] ?? ( 'strip' === $context ? array() : ( 'data' === $context ? $GLOBALS['allowedtags'] : $context ) );
		foreach ( $inputs as $input ) {
			echo "kses\t$mode\t$context\t", bin2hex( $input ), "\t", bin2hex( wp_kses( $input, $allowed ) ), "\n";
		}
	}
	remove_filter( 'wp_kses_force_legacy_parser', $force_legacy );
}

$switch_input = '<p>a<script>alert(1)</script>&amp</p>';
foreach ( array( true, false, 1, 0, '0', 'no', '', 0.5, array(), array( 0 ), null ) as $answer ) {
	$filter = static function () use ( $answer ) {
		return $answer;
	};
	add_filter( 'wp_kses_force_legacy_parser', $filter, 20 );
	echo "switch\t", bin2hex( wp_json_encode( $answer ) ), "\t", bin2hex( $switch_input ), "\t", bin2hex( wp_kses_post( $switch_input ) ), "\n";
	remove_filter( 'wp_kses_force_legacy_parser', $filter, 20 );
}
