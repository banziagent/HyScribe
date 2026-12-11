( 	/**
	 * Announces the upload failure and wires up its dismiss button.
	 *
	 * @param {JQueryStatic} $                   The jQuery object.
	 * @param {Object}       args                PHP exports.
	 * @param {string}       args.speakMessage   Message announced to assistive technology.
	 * @param {string}       args.buttonSelector Selector for the notice's dismiss button.
	 * @return {void}
	 */
	( $, { speakMessage, buttonSelector } ) => {
		setTimeout( () => wp.a11y.speak( speakMessage ), 1500 );
		$( buttonSelector ).on( 'click', function () {
			$( this )
				.parents( 'div.media-item' )
				.slideUp( 200, function () {
					$( this ).remove();
					wp.a11y.speak( wp.i18n.__( 'Error dismissed.' ) );
					$( '#plupload-browse-button' ).trigger( 'focus' );
				} );
		} );
	} )( jQuery, 