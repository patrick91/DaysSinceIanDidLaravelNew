use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

// "Get ready to reset the clock" posted at 12:44 PM GMT on Nov 16, 2026,
// ahead of Mostly Technical 158, where he laravel new'd LaraJobs...
const TWEETED_AT: &str = "2026-11-16T12:44:00Z";
const TWEET_URL: &str = "https://x.com/IanLandsman/status/2122309882250735637";
const EPISODE_URL: &str = "https://mostlytechnical.com/episodes/158-oops-ian-did-it-again";

const SECONDS_PER_DAY: i64 = 86_400;

pub async fn show() -> View {
    let tweeted_at: Timestamp = TWEETED_AT.parse().expect("TWEETED_AT is a valid timestamp");
    let elapsed = tweeted_at.diff_in_seconds(&laravel::now().timestamp()).max(0);

    view(
        "counter",
        data! {
            tweeted_at,
            tweet_url => TWEET_URL,
            episode_url => EPISODE_URL,
            days => elapsed / SECONDS_PER_DAY,
            clock => clock(elapsed % SECONDS_PER_DAY),
        },
    )
}

fn clock(seconds: i64) -> String {
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}
