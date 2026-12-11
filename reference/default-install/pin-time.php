<?php
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// Moves the dates a fixture build wrote to a fixed install time, so the
// tests' clocks and the goldens' dates hold whatever day the fixture is
// built on:
//   php pin-time.php <build start, Unix time> '<Y-m-d H:i:s>' [base dump] < dump > pinned dump
// Every date (UTC, as the fixtures' gmt_offset is 0) and every ten digit
// Unix time between an hour before the build started and 181 days after it
// (admin_email_lifespan is six 30 day months ahead) moves by one shift: the one
// that puts the earliest of them at the given time. Fractions, such as
// doing_cron's, keep their digits, and every value keeps its length, so
// serialized lengths still hold. Dates outside that span, such as the
// Theme Test Data's own, are left as they are, and so are the values of the
// base dump a fixture was made from, already pinned.

$start = (int) $argv[1];
$at    = $argv[2];
$from  = $start - 3600;
$to    = $start + 181 * 86400;
$sql   = stream_get_contents( STDIN );

$date = '/\d{4}-\d\d-\d\d \d\d:\d\d:\d\d/';
$unix = '/(?<!\d)\d{10}(?!\d)/';
$utc  = fn( $s ) => ( new DateTimeImmutable( $s, new DateTimeZone( 'UTC' ) ) )->getTimestamp();

$base = array();
if ( isset( $argv[3] ) ) {
	$old = file_get_contents( $argv[3] );
	preg_match_all( $date, $old, $m );
	foreach ( $m[0] as $s ) {
		$base[ $utc( $s ) ] = true;
	}
	preg_match_all( $unix, $old, $m );
	foreach ( $m[0] as $s ) {
		$base[ (int) $s ] = true;
	}
}
$in = fn( $t ) => $t >= $from && $t <= $to && ! isset( $base[ $t ] );

$seen = array();
preg_match_all( $date, $sql, $m );
foreach ( $m[0] as $s ) {
	$seen[] = $utc( $s );
}
preg_match_all( $unix, $sql, $m );
foreach ( $m[0] as $s ) {
	$seen[] = (int) $s;
}
$seen = array_filter( $seen, $in );
if ( ! $seen ) {
	fwrite( STDERR, "no date of this build in the dump\n" );
	exit( 1 );
}
$shift = $utc( $at ) - min( $seen );

$sql = preg_replace_callback(
	$date,
	fn( $x ) => $in( $utc( $x[0] ) ) ? gmdate( 'Y-m-d H:i:s', $utc( $x[0] ) + $shift ) : $x[0],
	$sql
);
$sql = preg_replace_callback(
	$unix,
	fn( $x ) => $in( (int) $x[0] ) ? (string) ( (int) $x[0] + $shift ) : $x[0],
	$sql
);
echo $sql;
fwrite( STDERR, "dates moved by $shift seconds, the earliest to $at\n" );
