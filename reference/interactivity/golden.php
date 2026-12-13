<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Prints wp_interactivity_process_directives() for directive markup, with
// no server state registered. Lines are
//   hex(markup)<TAB>hex(processed)
// Read only.

require '/var/www/html/wp-load.php';

$ctx = function ( $context, $inner ) {
	return "<div data-wp-interactive=\"test\" data-wp-context='" . wp_json_encode( $context ) . "'>$inner</div>";
};
$context = array(
	'yes'    => true,
	'no'     => false,
	'zero'   => 0,
	'one'    => 1,
	'half'   => 1.5,
	'text'   => 'hello "world"',
	'empty'  => '',
	'list'   => array( 1, 2, 3 ),
	'map'    => array( 'a' => array( 'b' => 'deep' ) ),
	'nil'    => null,
	'color'  => 'red',
	'style'  => ' color: blue ;; ',
);

$cases = array(
	'plain text',
	'<p>no directives</p>',
	'<div data-wp-bind--hidden="state.missing" hidden>x</div>',
	'<div data-wp-interactive="test"><button data-wp-bind--aria-expanded="state.open" aria-expanded="false">b</button></div>',
	'<div data-wp-interactive="test"><button data-wp-bind--aria-expanded="!state.open">b</button></div>',
	'<div data-wp-interactive="test"><span data-wp-class--active="state.on" class="x active">s</span></div>',
	'<div data-wp-interactive="test"><span data-wp-class--active="!state.on" class="x">s</span></div>',
	'<div data-wp-interactive="test"><span data-wp-class--0="!state.on" data-wp-class--a---b="!state.on" data-wp-class--c----d="!state.on">s</span></div>',
	'<div data-wp-interactive="test"><span data-wp-style--color="state.c" style="color:red;margin:0">s</span></div>',
	'<div data-wp-interactive="test"><span data-wp-style--color="!state.c">s</span></div>',
	'<div data-wp-interactive="test"><span data-wp-bind--onclick="!state.x" data-wp-bind---id="!state.x" data-wp-bind--title---u="!state.x">s</span></div>',
	'<div data-wp-interactive=\'{"namespace":"test"}\'><b data-wp-bind--title="!state.x">j</b></div>',
	'<div data-wp-interactive="other::x"><b data-wp-bind--title="test::!state.x">n</b></div>',
	'<div data-wp-interactive="%bad"><b data-wp-bind--title="!state.x">n</b></div>',
	'<div data-wp-interactive><b data-wp-bind--title="!state.x">n</b></div>',
	'<b data-wp-bind--title="!state.x">no namespace</b>',
	'<div data-wp-interactive="test"><b data-wp-bind--title="">e</b><b data-wp-bind--title>e</b><b data-wp-bind--title="1">n</b><b data-wp-bind--title="null">n</b></div>',
	'<div data-wp-interactive="test"><div>unclosed</div>',
	'<div data-wp-interactive="test"></span><b data-wp-bind--title="!state.x">u</b></div>',
	'<div data-wp-interactive="test"><img data-wp-bind--alt="!state.x"><br data-wp-class--z="!state.x"><b data-wp-bind--title="!state.x">v</b></div>',
	'<div data-wp-interactive="test"><svg data-wp-bind--x="!state.x"><svg/><path data-wp-bind--d="!state.x"></path></svg><b data-wp-bind--title="!state.x">after</b></div>',
	'<div data-wp-interactive="test"><math><mi data-wp-bind--x="!state.x">x</mi></math></div>',
	'<div data-wp-interactive="test"><textarea data-wp-bind--title="!state.x"><b></textarea></div>',
	'<div data-wp-interactive="test" data-wp-bind--data-x="!state.x" data-wp-bind--DATA-Y="state.x" data-wp-bind--abcd-e="!state.x" data-wp-bind--abcde="!state.x">d</div>',
	'<div data-wp--x="!state.x" data-wp-bind--="!state.x" data-wp-b.ad="!state.x" data-wp-="1">names</div>',
);
foreach ( array( 'yes', 'no', 'zero', 'one', 'half', 'text', 'empty', 'list', 'map', 'map.a', 'map.a.b', 'map.a.b.c', 'nil', 'missing', 'list.length', 'text.length', 'map.length', 'list.1', '!yes', '!empty', '!list' ) as $path ) {
	foreach ( array( 'aria-label', 'title', 'hidden' ) as $attribute ) {
		$cases[] = $ctx( $context, "<i data-wp-bind--$attribute=\"context.$path\" $attribute=\"old\">p</i>" );
	}
	$cases[] = $ctx( $context, "<i data-wp-class--on=\"context.$path\" class=\"on\">c</i>" );
	// trim() of an array is a fatal error in PHP.
	if ( ! in_array( $path, array( 'list', 'map', 'map.a' ), true ) ) {
		$cases[] = $ctx( $context, "<i data-wp-style--color=\"context.$path\" style=\"margin: 0; color: green\">s</i>" );
	}
}
$cases[] = $ctx( $context, '<i data-wp-style--color="context.color" style="background:url(http://x); color: green">s</i>' );
$cases[] = $ctx( $context, '<i data-wp-style--color="context.style">s</i>' );
$cases[] = $ctx( $context, '<i data-wp-style--color="context.missing" style="color: green">s</i>' );
$cases[] = $ctx( $context, '<i data-wp-style--color="context.missing" style=";;">s</i>' );
$cases[] = $ctx( $context, '<i data-wp-style--color="context.missing" style="color">s</i>' );
$cases[] = $ctx( array( 'a' => array( 'x' => 1, 'y' => 2 ) ), $ctx( array( 'a' => array( 'y' => 3 ), 'b' => true ), '<i data-wp-bind--title="context.a.x" data-wp-bind--lang="context.a.y" data-wp-bind--dir="context.b">n</i>' ) . '<i data-wp-bind--lang="context.a.y" data-wp-bind--dir="context.b">after</i>' );
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'{"a":1}\' data-wp-context--x=\'{"a":2}\' data-wp-context---u=\'{"b":3}\'><i data-wp-bind--title="context.a" data-wp-bind--lang="context.b">c</i></div>';
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'other::{"a":1}\'><i data-wp-bind--title="other::context.a">o</i></div>';
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'[1,2]\'><i data-wp-bind--title="context.0">l</i></div>';
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'"str"\'><i data-wp-bind--title="context.0">s</i></div>';
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'{"a":1}\'><img data-wp-context=\'{"a":2}\'><i data-wp-bind--title="context.a">void</i></div>';
$cases[] = '<div data-wp-interactive="a"><div data-wp-interactive="b"></div><i data-wp-bind--title="!state.x">pop</i></div>';
$cases[] = '<div data-wp-interactive="test"><span data-wp-style="!state.x" data-wp-style--0="!state.x" data-wp-style--color---u="!state.x" data-wp-style--margin="state.x">s</span></div>';
$cases[] = '<div data-wp-interactive="test"><span data-wp-bind.x="!state.x" data-wp-bindx--title="!state.x" data-wp-bind--lang="!state.x">p</span></div>';
$cases[] = '<div data-wp-interactive="test"><svg><g><svg><path/></svg></g></svg><b data-wp-bind--title="!state.x">nested</b></div>';
$cases[] = '<div data-wp-interactive="test"><span><b></span></b><i data-wp-bind--title="!state.x">rebalanced</i></div>';
$cases[] = '<div data-wp-interactive="a" data-wp-context=\'{"v":"A"}\'><div data-wp-interactive="b"></div><i data-wp-bind--title="context.v">popped</i></div>';
$cases[] = $ctx( $context, '<i data-wp-bind--abcd-="context.no" data-wp-bind--a.b="context.yes" data-wp-bind--a---b-="context.yes">suffixes</i>' );
$cases[] = "<div data-wp-interactive=\"test\" data-wp-context='test::\n{\"a\":1}'><i data-wp-bind--title=\"context.a\">newline</i></div>";
$cases[] = "<div data-wp-interactive=\"test\" data-wp-context='test::{\"a\":1}'><i data-wp-bind--title=\"context.a\">explicit</i></div>";
// data-wp-text: the first plain entry replaces the content between the tag
// and its closer, escaped twice, or empties it.
foreach ( array( 'yes', 'no', 'zero', 'one', 'half', 'text', 'empty', 'list', 'nil', 'missing', 'list.length', '!yes' ) as $path ) {
	$cases[] = $ctx( $context, "<i data-wp-text=\"context.$path\">old <b>x</b></i>" );
}
$cases[] = $ctx( array( 't' => '<a> & "b"' ), '<i data-wp-text="context.t">old</i>' );
$cases[] = $ctx( $context, '<i data-wp-text--x="context.text" data-wp-text---u="context.text">kept</i><i data-wp-text="" data-wp-text--y="context.one">empty value</i>' );
$cases[] = $ctx( $context, '<textarea data-wp-text="context.text">special</textarea><img data-wp-text="context.text"><b data-wp-text="context.text"></b>' );
$cases[] = $ctx( $context, '<p data-wp-text="context.text">a <b data-wp-bind--title="context.text">inner</b> c</p><i data-wp-bind--title="context.one">after</i>' );
$cases[] = $ctx( $context, '<p data-wp-text="context.text"><p data-wp-text="context.one">nested</p></p>' );
$cases[] = $ctx( $context, '<svg><text data-wp-text="context.text">in svg</text></svg><i data-wp-text="context.one">x</i>' );
// Since 7.1.4 a binding on an `object` that could change what it loads is
// removed, the directive with it.
$cases[] = $ctx( array( 'u' => 'https://example.test/a.pdf', 'w' => 20 ), '<object data="a.pdf" type="application/pdf" data-wp-bind--data="context.u" data-wp-bind--type="context.u" data-wp-bind--width="context.w" data-wp-bind--Height="context.w">o</object>' );
$cases[] = $ctx( array( 'u' => 'x' ), '<object data-wp-bind--aria-label="context.u" data-wp-bind--data-x="context.u" data-wp-bind--data-wp-bind--data="context.u" data-wp-bind--class="context.u" data-wp-bind--dir="context.u" data-wp-bind--hidden="context.u" data-wp-bind--id="context.u" data-wp-bind--lang="context.u" data-wp-bind--role="context.u" data-wp-bind--style="context.u" data-wp-bind--tabindex="context.u" data-wp-bind--title="context.u" data-wp-bind--onclick="context.u" data-wp-bind--form="context.u" data-wp-bind--data---u="context.u" data-wp-bind--="context.u">o</object>' );
$cases[] = $ctx( array( 'u' => 'x' ), '<OBJECT DATA-WP-BIND--DATA="context.u" data-wp-bind--usemap="context.u"></OBJECT><embed data-wp-bind--src="context.u"><div data-wp-bind--data="context.u">d</div>' );
$cases[] = $ctx( array( 'u' => 'x' ), '<object data-wp-bind--0="context.u">o</object><i data-wp-bind--0="context.u">i</i>' );
// WordPress 7.2 removes a bound event handler attribute with its directive,
// before any other check.
$cases[] = $ctx( array( 'u' => 'x' ), '<i onclick="a" data-wp-bind--onclick="context.u" data-wp-bind--onclick---u="context.u" data-wp-bind--on="context.u" data-wp-bind--ONFOCUS="context.u" data-wp-bind--title="context.u">h</i>' );
$cases[] = $ctx( array( 'u' => 'x' ), '<object data-wp-bind--onclick="context.u" data-wp-bind--data="context.u">h</object><img data-wp-bind--onerror="context.u" data-wp-bind--alt="context.u">' );
$cases[] = $ctx( array( 'u' => 'x' ), '<i data-wp-bind--one="context.u" data-wp-bind--o="context.u" data-wp-bind---onclick="context.u" data-wp-bind--aria-onclick="context.u">h</i>' );
// data-wp-html renders only the token wp_interactivity_as_dangerous_html()
// returns; nothing in HyScribe creates one, so a valid host is emptied.
$cases[] = $ctx( $context, '<i data-wp-html="context.text">old <b data-wp-bind--title="context.one">x</b></i><b data-wp-bind--title="context.one">after</b>' );
$cases[] = $ctx( $context, '<i data-wp-html="state.missing">old</i><i data-wp-html>valueless</i><i data-wp-html="">empty</i><i data-wp-html="!context.no">negated</i>' );
$cases[] = $ctx( $context, '<i data-wp-html--x="context.text" data-wp-html---u="context.text">only suffixes</i><i data-wp-html--x="context.text" data-wp-html="context.text">plain too</i>' );
$cases[] = $ctx( $context, '<i data-wp-html="context.text" data-wp-text="context.text">text wins</i><i data-wp-html="context.text" data-wp-text--x="context.text">suffixed text</i><i data-wp-html="context.text" data-wp-text="">empty text</i>' );
$cases[] = $ctx( $context, '<img data-wp-html="context.text"><br data-wp-html="context.text"><textarea data-wp-html="context.text">special</textarea><script data-wp-html="context.text">s</script><svg><g data-wp-html="context.text">v</g></svg><b data-wp-html="context.text">v</b>' );
$cases[] = $ctx( $context, '<i data-wp-html="__proto__::x">p</i><i data-wp-html="constructor::x">c</i><i data-wp-html="prototype::x">r</i><i data-wp-html="Constructor::x">C</i><i data-wp-html="a::__proto__">m</i><i data-wp-html="test::context.text">n</i>' );
$cases[] = $ctx( $context, '<i data-wp-html--constructor="context.text">a</i><i data-wp-html--x--__proto__="context.text">b</i><i data-wp-html---Prototype="context.text">c</i><i data-wp-html--_-constructor-="context.text">d</i><i data-wp-html="context.text" data-wp-class--constructor="context.yes">e</i>' );
$cases[] = $ctx( $context, '<i data-wp-html="context.text" data-wp-text="__proto__::context.text">reserved text</i><i data-wp-html="context.text" data-wp-text--constructor="context.text">reserved suffix</i>' );
$cases[] = $ctx( $context, '<i data-wp-html="context.text" data-wp-class--a="context.yes" data-wp-bind--title="context.one" data-wp-style--color="context.color">other directives</i>' );
$cases[] = $ctx( $context, '<div data-wp-html="context.text"><p data-wp-html="context.text">nested</p></div><div data-wp-html="context.text"><div data-wp-context=\'{"one":2}\'>x</div></div><b data-wp-bind--title="context.one">after</b>' );
$cases[] = '<div data-wp-interactive="a" data-wp-context=\'{"v":"A"}\'><div data-wp-interactive="b" data-wp-html="context.v">inner</div><i data-wp-bind--title="context.v">popped</i></div>';
$cases[] = '<div data-wp-interactive="a"><div data-wp-interactive="b" data-wp-context=\'{"v":"B"}\' data-wp-html="context.v">inner</div></div>';
$cases[] = '<div data-wp-interactive="test"><b data-wp-html="context.text">unclosed</div>';
$cases[] = '<div data-wp-interactive="test"><b data-wp-html="context.text">x';
$cases[] = $ctx( $context, '<i data-wp-html="context.text"> </i><i data-wp-html="context.text"></i>' );
// data-wp-each renders a template's inner markup after it for each item of a
// list, with the item in the context under the suffix's camelCase name, and
// marks each top-level element with data-wp-each-child.
$items = array(
	'list'  => array( 'a', 'b', 'c' ),
	'rows'  => array( array( 'n' => 1, 'k' => array( 'x' => 'p' ) ), array( 'n' => 2 ), array( 'n' => 0 ) ),
	'map'   => array( 'a' => 1, 'b' => 2 ),
	'none'  => array(),
	'text'  => 'abc',
	'one'   => 1,
	'sparse' => array( 1 => 'a', 2 => 'b' ),
	'nils'  => array( null, false, 0, '' ),
	'nested' => array( array( 'tags' => array( 't1', 't2' ) ), array( 'tags' => array() ), array( 'tags' => array( 't3' ) ) ),
	'yes'   => true,
	'item'  => 'outer',
);
$each = function ( $markup ) use ( $ctx, $items ) {
	return $ctx( $items, $markup );
};
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each--post="context.list"><li data-wp-text="context.post">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each--my-post-item="context.list"><li data-wp-text="context.myPostItem">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each--My-Post-="context.list"><li data-wp-text="context.myPost">x</li></template><template data-wp-each--a--b="context.list"><li data-wp-text="context.a--b">y</li></template><template data-wp-each---="context.list"><li data-wp-text="context.item">z</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each--1="context.list"><li data-wp-text="context.1">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.rows"><li data-wp-bind--title="context.item.n" data-wp-class--on="context.item.n" data-wp-text="context.item.k.x">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.rows"><li data-wp-bind--title="context.item.n">x</li><li>second</li><img data-wp-bind--alt="context.item.n"><br></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li>a</li><li>b</li></template><template data-wp-each="context.list"><li>c</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"> <li>pad</li> </template></ul>' );
$cases[] = $each( "<ul><template data-wp-each=\"context.list\">\n\t<li>pad</li>\n</template></ul>" );
$cases[] = $each( '<ul><template data-wp-each="context.list"><!-- c --></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li>a</li>tail</template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list">head<li>a</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list">text</template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item"></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"></li><li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li>a</li></template>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li>a</li>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li>a</li><b data-wp-bind--title="context.one">tail' );
foreach ( array( 'map', 'none', 'text', 'one', 'sparse', 'nils', 'yes', 'missing', 'list.length', 'list.0', '!yes', '!none' ) as $path ) {
	$cases[] = $each( "<ul><template data-wp-each=\"context.$path\"><li data-wp-text=\"context.item\">x</li></template></ul>" );
}
$cases[] = $each( '<ul><template data-wp-each="context.nils"><li data-wp-text="context.item">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.nested"><li><template data-wp-each--tag="context.item.tags"><b data-wp-text="context.tag">t</b></template></li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.nested"><li data-wp-each-child="x"><template data-wp-each--tag="context.item.tags"><b data-wp-text="context.tag">t</b></template></li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><template data-wp-each="context.list"><li data-wp-text="context.item">y</li></template></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template><li data-wp-each-child="m">manual</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template><li data-wp-each-child>manual</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template><li data-wp-each-child="">empty</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template><li data-wp-each-child="0">zero</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template><li data-wp-each-childish="1">other</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template>text<li data-wp-each-child="m">later</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template></ul><p data-wp-each-child="m">far</p>' );
$cases[] = $each( '<ul><li data-wp-each-child="a" data-wp-bind--title="context.one"><b data-wp-bind--title="context.one">in</b></li><li data-wp-bind--title="context.one">out</li></ul>' );
$cases[] = $each( '<ul><img data-wp-each-child="a" data-wp-bind--alt="context.one"><li data-wp-bind--title="context.one">out</li></ul>' );
$cases[] = $each( '<ul><li data-wp-each-child="a"><b>unclosed</li><li data-wp-bind--title="context.one">out</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list" data-wp-each--x="context.list"><li>a</li></template><template data-wp-each---u="context.list"><li>b</li></template><template data-wp-each--x---u="context.list"><li>c</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each--x---u="context.list"><li>c</li></template><li data-wp-bind--title="context.one">after</li></ul>' );
$cases[] = $each( '<ul><div data-wp-each="context.list"><li data-wp-bind--title="context.one">a</li></div><li data-wp-bind--title="context.one">b</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="test::context.list"><li data-wp-text="context.item">x</li></template><template data-wp-each="other::context.list"><li>y</li></template></ul>' );
$cases[] = '<div data-wp-interactive="test" data-wp-context=\'{"list":[1,2]}\'><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template></div>';
$cases[] = '<div data-wp-context=\'{"list":[1,2]}\'><template data-wp-each="context.list"><li data-wp-text="context.item">x</li></template></div>';
$cases[] = '<div data-wp-interactive="a" data-wp-context=\'{"list":[1,2]}\'><template data-wp-each="context.list"><li data-wp-interactive="b" data-wp-context=\'{"item":"inner"}\'><i data-wp-text="context.item">x</i></li><li data-wp-text="context.item">y</li></template><i data-wp-text="context.item">after</i></div>';
$cases[] = $each( '<ul><template data-wp-each="context.rows"><li data-wp-context=\'{"item":{"n":9,"extra":1}}\'><i data-wp-bind--title="context.item.n" data-wp-bind--lang="context.item.extra">x</i></li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.rows" data-wp-context=\'{"item":"on-template"}\'><li data-wp-text="context.item.n">x</li></template><li data-wp-text="context.item">after</li></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list" data-wp-bind--title="context.one" data-wp-class--c="context.yes"><li data-wp-text="context.item">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list" data-wp-text="context.one"><li data-wp-text="context.item">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list" data-wp-html="context.text"><li data-wp-text="context.item">x</li></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-wp-text="context.item">x</li><svg><path data-wp-bind--d="context.item"/></svg></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><svg data-wp-bind--d="context.item"><path/></svg></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><script>s</script></template></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><textarea data-wp-bind--title="context.item">t</textarea><li>b</li></template></ul>' );
$cases[] = $each( '<ul><TEMPLATE data-wp-each="context.list"><LI data-wp-text="context.item">x</LI></TEMPLATE></ul>' );
$cases[] = $each( '<ul><template data-wp-each="context.list"><li data-WP-text="context.item" DATA-wp-each-CHILD2="z">x</li></template><li data-wp-bind--title="context.one">after</li></ul>' );
$cases[] = $each( '<template><template data-wp-each="context.list"><li>in</li></template></template><i data-wp-bind--title="context.one">after</i>' );
$cases[] = $each( '<template data-wp-each="context.list"><li>a</li><template><li>b</li></template><li>c</li></template><i data-wp-bind--title="context.one">after</i>' );
$cases[] = $each( '<template data-wp-each="context.list"><li>a</li><template data-wp-each="context.list"><li>b</li></template></template>' );
$cases[] = '<template data-wp-each="test::context.list"><li>no namespace</li></template><i data-wp-bind--title="!state.x">after</i>';
// data-wp-router-region leaves the markup as it is, and other directives
// are processed.
$cases[] = $ctx( $context, '<div data-wp-router-region="r" data-wp-bind--title="context.one"><i data-wp-text="context.text">x</i></div>' );
$cases[] = $ctx( $context, '<div data-wp-router-region data-wp-context=\'{"one":2}\'><i data-wp-bind--title="context.one">x</i></div><i data-wp-bind--title="context.one">after</i>' );
$cases[] = $ctx( $context, '<div data-wp-router-region="a"><div data-wp-router-region="b"><i data-wp-bind--title="context.one">x</i></div></div>' );
$cases[] = $ctx( $context, '<div data-wp-router-region="a"><i data-wp-bind--title="context.one">x</div>' );
$cases[] = $ctx( $context, '<div data-wp-router-region="a" data-wp-each="context.list"><template data-wp-each="context.list" data-wp-router-region="x"><li>a</li></template></div>' );
$cases[] = $ctx( $context, '<div data-wp-router-region="a" data-wp-html="context.text">h</div><div data-wp-router-region="a" data-wp-text="context.text">t</div>' );
$cases[] = $ctx( $context, '<div data-wp-router-region--x="a" data-wp-router-region---u="b">s</div>' );
foreach ( $cases as $markup ) {
	echo bin2hex( $markup ), "\t", bin2hex( wp_interactivity_process_directives( $markup ) ), "\n";
}
