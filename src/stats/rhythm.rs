use std::collections::BTreeMap;

use anyhow::Result;
use chrono::{Days, Local, NaiveDate};
use rusqlite::Connection;

use super::Totals;

// Agents that stay silent for longer than this are considered idle.
const PAUSE: i64 = 5 * 60;

/// How the work was spread over time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rhythm {
    /// Seconds agents worked, summed over parallel sessions.
    pub agent_seconds: i64,
    pub longest_run: i64,
    pub peak_parallel: i64,
    pub peak_at: i64,
    pub streak: i64,
    pub best_streak: i64,
}

impl Rhythm {
    pub fn load(db: &Connection, clause: &str, days: &BTreeMap<NaiveDate, Totals>) -> Result<Self> {
        let mut query = db.prepare(&format!(
            "SELECT session, at FROM event WHERE at > 0 AND kind != 'session' AND key NOT LIKE '%:usage' AND {clause} ORDER BY session, at"
        ))?;
        let stamps = query.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let runs = runs(&stamps);
        let (peak_parallel, peak_at) = peak(&runs);
        let active: Vec<NaiveDate> = days.iter().filter(|(_, totals)| totals.prompts > 0).map(|(day, _)| *day).collect();
        let (streak, best_streak) = streaks(&active, Local::now().date_naive());
        Ok(Self {
            agent_seconds: runs.iter().map(|(from, to)| to - from).sum(),
            longest_run: runs.iter().map(|(from, to)| to - from).max().unwrap_or_default(),
            peak_parallel,
            peak_at,
            streak,
            best_streak,
        })
    }
}

// Splits every session into stretches without long pauses.
fn runs(stamps: &[(String, i64)]) -> Vec<(i64, i64)> {
    stamps
        .chunk_by(|(session, at), (next_session, next)| session == next_session && next - at <= PAUSE)
        .map(|run| (run[0].1, run[run.len() - 1].1))
        .collect()
}

fn peak(runs: &[(i64, i64)]) -> (i64, i64) {
    let mut edges: Vec<(i64, i64)> = runs.iter().flat_map(|(from, to)| [(*from, 1), (to + 1, -1)]).collect();
    edges.sort_unstable();
    let mut running = 0;
    let mut best = (0, 0);
    for (at, change) in edges {
        running += change;
        if running > best.0 {
            best = (running, at);
        }
    }
    best
}

// Today without prompts yet does not break the current streak.
fn streaks(days: &[NaiveDate], today: NaiveDate) -> (i64, i64) {
    let lengths: Vec<(NaiveDate, i64)> =
        days.chunk_by(|day, next| *day + Days::new(1) == *next).map(|streak| (streak[streak.len() - 1], streak.len() as i64)).collect();
    let current = lengths.last().filter(|(last, _)| *last + Days::new(1) >= today).map_or(0, |(_, length)| *length);
    (current, lengths.iter().map(|(_, length)| *length).max().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_ends_a_run_and_overlap_counts_as_parallel() {
        let stamps = [("a", 0), ("a", 100), ("a", 1000), ("b", 50), ("b", 90)].map(|(session, at)| (session.to_string(), at));
        let runs = runs(&stamps);
        assert_eq!(runs, [(0, 100), (1000, 1000), (50, 90)]);
        assert_eq!(peak(&runs), (2, 50));
    }

    #[test]
    fn a_streak_survives_until_the_end_of_the_next_day() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let days = [day(1), day(2), day(3), day(10), day(11)];
        assert_eq!(streaks(&days, day(12)), (2, 3));
        assert_eq!(streaks(&days, day(13)), (0, 3));
    }
}
