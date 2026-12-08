use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

// "Oh shit yes!!!!" posted at 11:18 PM GMT on Dec 8, 2026, owning up to the
// internal tool he laravel new'd that Monday...
const TWEETED_AT: &str = "2026-12-08T23:18:00Z";
const TWEET_URL: &str = "https://x.com/IanLandsman/status/2130441955117085007";

const SECONDS_PER_DAY: i64 = 86_400;

pub async fn show() -> View {
    let tweeted_at: Timestamp = TWEETED_AT.parse().expect("TWEETED_AT is a valid timestamp");
    let elapsed = tweeted_at.diff_in_seconds(&laravel::now().timestamp()).max(0);

    view(
        "counter",
        data! {
            tweeted_at,
            tweet_url => TWEET_URL,
            days => elapsed / SECONDS_PER_DAY,
            clock => clock(elapsed % SECONDS_PER_DAY),
        },
    )
}

fn clock(seconds: i64) -> String {
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}
