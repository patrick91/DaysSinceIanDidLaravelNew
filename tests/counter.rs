use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_clock_starts_the_moment_he_tweeted(app: Application) {
    assert_counter(&app, "2026-12-08T23:18:00Z", 0, "00:00:00").await;
}

#[laravel::test]
async fn the_clock_runs_through_the_night(app: Application) {
    assert_counter(&app, "2026-12-09T07:03:45Z", 0, "07:45:45").await;
}

#[laravel::test]
async fn no_day_has_passed_one_second_before_a_full_day(app: Application) {
    assert_counter(&app, "2026-12-09T23:17:59Z", 0, "23:59:59").await;
}

#[laravel::test]
async fn one_day_has_passed_exactly_one_day_later(app: Application) {
    assert_counter(&app, "2026-12-09T23:18:00Z", 1, "00:00:00").await;
}

#[laravel::test]
async fn the_days_keep_counting_a_year_later(app: Application) {
    assert_counter(&app, "2027-12-08T23:18:01Z", 365, "00:00:01").await;
}

#[laravel::test]
async fn the_clock_never_goes_negative_before_the_tweet(app: Application) {
    assert_counter(&app, "2026-12-08T23:17:00Z", 0, "00:00:00").await;
}

#[laravel::test]
async fn it_quotes_and_links_to_the_tweet(app: Application) {
    app.get("/")
        .await
        .assert_see("https://x.com/IanLandsman/status/2130441955117085007")
        .assert_see("Oh shit yes!!!! It’s an internal tool so I didn’t think about it that way 😂 Monday it started.");
}

#[laravel::test]
async fn it_shows_when_ian_tweeted(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<time datetime="2026-12-08T23:18:00Z">Dec 8, 2026 · 11:18 PM UTC</time>"#)
        .assert_see_html(r#"<time datetime="2026-12-08T23:18:00Z">Dec 8, 2026</time>"#);
}

#[laravel::test]
async fn it_pluralizes_the_unit(app: Application) {
    for (now, unit) in [
        ("2026-12-09T12:00:00Z", "days"),
        ("2026-12-10T12:00:00Z", "day"),
        ("2026-12-11T12:00:00Z", "days"),
    ] {
        app.travel_to(timestamp(now));

        app.get("/")
            .await
            .assert_see_html(&format!("<span data-unit>{unit}</span> since Ian did"));
    }
}

async fn assert_counter(app: &Application, now: &str, days: i64, clock: &str) {
    app.travel_to(timestamp(now));

    app.get("/")
        .await
        .assert_ok()
        .assert_view_has("days", days)
        .assert_view_has("clock", clock);
}

fn timestamp(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}
