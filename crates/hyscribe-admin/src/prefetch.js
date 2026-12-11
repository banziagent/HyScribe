( /**
 * Prefetches the page's rel=prefetch links with fetch() in browsers that do not support rel=prefetch.
 *
 * @link https://caniuse.com/link-rel-prefetch
 */
() => {
	if ( document.createElement( 'link' ).relList?.supports?.( 'prefetch' ) ) {
		return;
	}

	const prefetch = () => {
		for ( const link of /** @type {NodeListOf<HTMLLinkElement>} */ ( document.querySelectorAll( 'link[rel~="prefetch"][href]' ) ) ) {
			fetch( link.href, { mode: 'no-cors', credentials: 'include', priority: 'low' } )
				.then( ( response ) => response.blob() )
				.catch( () => {} );
		}
	};

	const schedule = () => {
		if ( 'requestIdleCallback' in window ) {
			window.requestIdleCallback( prefetch );
		} else {
			setTimeout( prefetch, 0 );
		}
	};

	if ( 'complete' === document.readyState ) {
		schedule();
	} else {
		window.addEventListener( 'load', schedule, { once: true } );
	}
} )();
//# sourceURL=wp_prefetch_admin_assets
