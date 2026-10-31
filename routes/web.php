<?php

use Carbon\CarbonImmutable;
use Illuminate\Support\Facades\Route;

Route::get('/', function () {
    // "I did it. Laravel New." posted at 3:00 AM GMT on Oct 31, 2026.
    $tweetedAt = CarbonImmutable::parse('2026-10-31 03:00:00', 'UTC');
    $elapsed = max(0, (int) $tweetedAt->diffInSeconds(now()));

    return view('counter', [
        'tweetedAt' => $tweetedAt,
        'tweetUrl' => 'https://x.com/IanLandsman/status/2116364629806907895',
        'days' => intdiv($elapsed, 86400),
        'clock' => gmdate('H:i:s', $elapsed % 86400),
    ]);
});
