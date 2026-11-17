<?php

use Carbon\CarbonImmutable;
use Illuminate\Support\Facades\Route;

Route::get('/', function () {
    // "Get ready to reset the clock" posted at 12:44 PM GMT on Nov 16, 2026,
    // ahead of Mostly Technical 158, where he laravel new'd LaraJobs.
    $tweetedAt = CarbonImmutable::parse('2026-11-16 12:44:00', 'UTC');
    $elapsed = max(0, (int) $tweetedAt->diffInSeconds(now()));

    return view('counter', [
        'tweetedAt' => $tweetedAt,
        'tweetUrl' => 'https://x.com/IanLandsman/status/2122309882250735637',
        'episodeUrl' => 'https://mostlytechnical.com/episodes/158-oops-ian-did-it-again',
        'days' => intdiv($elapsed, 86400),
        'clock' => gmdate('H:i:s', $elapsed % 86400),
    ]);
});
