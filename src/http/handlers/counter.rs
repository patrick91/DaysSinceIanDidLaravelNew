use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use laravel::view::View;
use serde::Serialize;

// When Ian owned up on X to each laravel new, oldest first...
const INCIDENTS: [&str; 3] = [
    // "I did it. Laravel New."
    "2026-10-31T03:00:00Z",
    // "Get ready to reset the clock", ahead of Mostly Technical 158, where he laravel new'd LaraJobs.
    "2026-11-16T12:44:00Z",
    // "Oh shit yes!!!!", owning up to the internal tool he laravel new'd that Monday.
    "2026-12-08T23:18:00Z",
];
const TWEET_URL: &str = "https://x.com/IanLandsman/status/2130441955117085007";

const SECONDS_PER_DAY: i64 = 86_400;
const HISTORY_DAYS: i64 = 90;

#[derive(Serialize)]
struct Run {
    days: i64,
    started_at: Timestamp,
    ended_at: Option<Timestamp>,
}

#[derive(Serialize)]
struct History {
    days: Vec<Day>,
    incidents: usize,
}

#[derive(Serialize)]
struct Day {
    date: Date,
    incidents: usize,
}

pub async fn show() -> View {
    let incidents = incidents();
    let now = laravel::now().timestamp();
    let tweeted_at = *incidents.last().expect("there is at least one incident");
    let elapsed = tweeted_at.diff_in_seconds(&now).max(0);

    view(
        "counter",
        data! {
            tweeted_at,
            tweet_url => TWEET_URL,
            days => elapsed / SECONDS_PER_DAY,
            clock => clock(elapsed % SECONDS_PER_DAY),
            longest_run => longest_run(&incidents, now),
            history => history(&incidents, laravel::time::today()),
        },
    )
}

fn incidents() -> Vec<Timestamp> {
    INCIDENTS
        .iter()
        .map(|at| at.parse().expect("INCIDENTS are valid timestamps"))
        .collect()
}

fn clock(seconds: i64) -> String {
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}

fn longest_run(incidents: &[Timestamp], now: Timestamp) -> Run {
    let ends = incidents.iter().skip(1).copied().map(Some).chain([None]);

    let (started_at, ended_at, seconds) = incidents
        .iter()
        .zip(ends)
        .map(|(&started_at, ended_at)| {
            (
                started_at,
                ended_at,
                started_at.diff_in_seconds(&ended_at.unwrap_or(now)).max(0),
            )
        })
        .max_by_key(|&(_, _, seconds)| seconds)
        .expect("there is at least one incident");

    Run {
        days: seconds / SECONDS_PER_DAY,
        started_at,
        ended_at,
    }
}

fn history(incidents: &[Timestamp], today: Date) -> History {
    let dates: Vec<Date> = incidents
        .iter()
        .map(|at| at.to_zoned_datetime(TimeZone::UTC).date())
        .collect();

    let days: Vec<Day> = (0..HISTORY_DAYS)
        .rev()
        .map(|ago| today.minus(ago.days()))
        .map(|date| Day {
            date,
            incidents: dates.iter().filter(|&&incident| incident == date).count(),
        })
        .collect();

    History {
        incidents: days.iter().map(|day| day.incidents).sum(),
        days,
    }
}
