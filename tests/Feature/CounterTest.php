<?php

use Illuminate\Support\Carbon;

beforeEach(fn () => $this->withoutVite());

it('counts the days since Ian did laravel new', function (string $now, int $days, string $clock) {
    $this->travelTo(Carbon::parse($now, 'UTC'));

    $this->get('/')
        ->assertOk()
        ->assertViewHas('days', $days)
        ->assertViewHas('clock', $clock);
})->with([
    'the moment he tweeted' => ['2026-10-31 03:00:00', 0, '00:00:00'],
    'later that morning' => ['2026-10-31 10:44:45', 0, '07:44:45'],
    'one second before a full day' => ['2026-11-01 02:59:59', 0, '23:59:59'],
    'exactly one day later' => ['2026-11-01 03:00:00', 1, '00:00:00'],
    'a year later' => ['2027-10-31 03:00:01', 365, '00:00:01'],
]);

it('links to the tweet', function () {
    $this->get('/')->assertSee('https://x.com/IanLandsman/status/2116364629806907895');
});

it('never goes negative before the tweet', function () {
    $this->travelTo(Carbon::parse('2026-10-30 12:00:00', 'UTC'));

    $this->get('/')->assertViewHas('days', 0)->assertViewHas('clock', '00:00:00');
});

it('pluralizes the unit', function (string $now, string $text) {
    $this->travelTo(Carbon::parse($now, 'UTC'));

    $this->get('/')->assertSee($text, escape: false);
})->with([
    ['2026-10-31 12:00:00', '<span data-unit>days</span> since Ian did'],
    ['2026-11-01 12:00:00', '<span data-unit>day</span> since Ian did'],
    ['2026-11-02 12:00:00', '<span data-unit>days</span> since Ian did'],
]);
