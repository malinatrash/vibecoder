use rust_glass::prelude::*;

use super::{Line, quiet};
use crate::board::Stat;
use crate::format;
use crate::stats::Snapshot;

pub fn show(stat: Stat, ui: &mut Ui, snapshot: &Snapshot) {
    let totals = &snapshot.totals;
    let rhythm = &snapshot.rhythm;
    let (value, caption) = match stat {
        Stat::Lines => (format::compact(totals.added), format!("{} removed", format::compact(totals.removed))),
        Stat::Prompts => (format::compact(totals.prompts), per_session(totals.prompts, totals.sessions)),
        Stat::Tokens => (format::compact(totals.tokens), format!("{} written by models", format::compact(totals.output))),
        Stat::Shipped => (
            format::compact(totals.ships()),
            format!(
                "{}, {}, {}",
                format::count(totals.commits, "commit"),
                format::count(totals.pushes, "push"),
                format::count(totals.pull_requests, "PR")
            ),
        ),
        Stat::Sessions => (format::compact(totals.sessions), format!("across {}", format::count(totals.projects, "project"))),
        Stat::AgentHours => (format::duration(rhythm.agent_seconds), format!("longest run {}", format::duration(rhythm.longest_run))),
        Stat::Parallel => (format::grouped(rhythm.peak_parallel), peak(rhythm.peak_at)),
        Stat::Streak => (format::count(rhythm.streak, "day"), format!("best {}", format::count(rhythm.best_streak, "day"))),
    };
    let area = ui.max_rect;
    let number = Rect::from_min_size(area.min, vec2(area.width(), 34.));
    Line::new(29.).weight(Weight::Semibold).show(ui, number, &value);
    quiet(ui).show(ui, Rect { min: vec2(area.min.x, area.max.y - 16.), max: area.max }, &caption);
}

fn per_session(prompts: i64, sessions: i64) -> String {
    if sessions == 0 { "no sessions".into() } else { format!("{:.1} per session", prompts as f64 / sessions as f64) }
}

fn peak(at: i64) -> String {
    use chrono::{DateTime, Local};
    let at = DateTime::from_timestamp(at, 0).filter(|_| at > 0).map(|at| at.with_timezone(&Local));
    at.map_or("sessions at once".into(), |at| format!("sessions, {}", at.format("%b %-d at %H:%M")))
}
