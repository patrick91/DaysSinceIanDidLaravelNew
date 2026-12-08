use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_clock_starts_the_moment_he_tweeted(app: Application) {
    assert_counter(&app, "2026-11-16T12:44:00Z", 0, "00:00:00").await;
}

#[laravel::test]
async fn the_clock_runs_later_that_evening(app: Application) {
    assert_counter(&app, "2026-11-16T20:29:45Z", 0, "07:45:45").await;
}

#[laravel::test]
async fn no_day_has_passed_one_second_before_a_full_day(app: Application) {
    assert_counter(&app, "2026-11-17T12:43:59Z", 0, "23:59:59").await;
}

#[laravel::test]
async fn one_day_has_passed_exactly_one_day_later(app: Application) {
    assert_counter(&app, "2026-11-17T12:44:00Z", 1, "00:00:00").await;
}

#[laravel::test]
async fn the_days_keep_counting_a_year_later(app: Application) {
    assert_counter(&app, "2027-11-16T12:44:01Z", 365, "00:00:01").await;
}

#[laravel::test]
async fn the_clock_never_goes_negative_before_the_tweet(app: Application) {
    assert_counter(&app, "2026-11-16T12:43:00Z", 0, "00:00:00").await;
}

#[laravel::test]
async fn it_links_to_the_tweet_and_the_episode(app: Application) {
    app.get("/")
        .await
        .assert_see("https://x.com/IanLandsman/status/2122309882250735637")
        .assert_see("https://mostlytechnical.com/episodes/158-oops-ian-did-it-again");
}

#[laravel::test]
async fn it_shows_when_ian_tweeted(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<time datetime="2026-11-16T12:44:00Z">Nov 16, 2026 · 12:44 PM UTC</time>"#)
        .assert_see_html(r#"<time datetime="2026-11-16T12:44:00Z">Nov 16, 2026</time>"#);
}

#[laravel::test]
async fn it_pluralizes_the_unit(app: Application) {
    for (now, unit) in [
        ("2026-11-16T18:00:00Z", "days"),
        ("2026-11-17T18:00:00Z", "day"),
        ("2026-11-18T18:00:00Z", "days"),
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
