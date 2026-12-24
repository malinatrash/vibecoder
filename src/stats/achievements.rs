use anyhow::Result;
use lucide_icons::Icon;
use rusqlite::Connection;

use super::{Filter, Rhythm, TOTALS, Totals, days};

#[derive(Clone, Debug)]
pub struct Achievement {
    pub name: &'static str,
    pub goal: &'static str,
    pub icon: Icon,
    pub value: i64,
    pub target: i64,
}

impl Achievement {
    pub fn unlocked(&self) -> bool {
        self.value >= self.target
    }

    pub fn progress(&self) -> f32 {
        (self.value as f32 / self.target as f32).min(1.)
    }
}

/// Achievements are for life: no filter applies to them.
pub fn load(db: &Connection) -> Result<Vec<Achievement>> {
    let totals = db.query_row(&format!("SELECT {TOTALS} FROM event"), [], |row| Totals::read(row, 0))?;
    let rhythm = Rhythm::load(db, "1", &days(db, Filter::default())?)?;
    let count = |sql: &str| db.query_row(sql, [], |row| row.get::<_, i64>(0));
    let agents = count("SELECT count(DISTINCT agent) FROM event WHERE kind IN ('prompt', 'session')")?;
    let languages = count("SELECT count(DISTINCT name) FROM event WHERE kind = 'edit' AND name != 'Other'")?;
    let night = count("SELECT count(*) FROM event WHERE kind = 'prompt' AND strftime('%H', at, 'unixepoch', 'localtime') < '05'")?;
    let weekend = count("SELECT count(*) FROM event WHERE kind = 'prompt' AND strftime('%w', at, 'unixepoch', 'localtime') IN ('0', '6')")?;
    let achievement = |name, goal, icon, value, target| Achievement { name, goal, icon, value, target };
    let mut list = vec![
        achievement("Hello, Agent", "Send your first prompt", Icon::Sparkles, totals.prompts, 1),
        achievement("Paper Mill", "Generate 100,000 lines", Icon::CodeXml, totals.added, 100_000),
        achievement("Million Line Club", "Generate 1,000,000 lines", Icon::Rocket, totals.added, 1_000_000),
        achievement("Token Billionaire", "Burn 1,000,000,000 tokens", Icon::Coins, totals.tokens, 1_000_000_000),
        achievement("Open Relationship", "Work with 4 different agents", Icon::Bot, agents, 4),
        achievement("Polyglot", "Ship code in 10 languages", Icon::Languages, languages, 10),
        achievement("Octopus", "Run 8 sessions at the same time", Icon::Layers, rhythm.peak_parallel, 8),
        achievement("On Fire", "Keep a 30 day streak", Icon::Flame, rhythm.best_streak, 30),
        achievement("Night Shift", "Send 250 prompts between midnight and 5 am", Icon::Moon, night, 250),
        achievement("Weekend Warrior", "Send 250 prompts on weekends", Icon::CalendarDays, weekend, 250),
        achievement("Ship It", "Push 500 times", Icon::GitBranch, totals.pushes, 500),
        achievement("Marathon", "Keep one session busy for 3 hours", Icon::Clock, rhythm.longest_run / 3600, 3),
        achievement("Unbreakable", "Survive 1,000 failed tool calls", Icon::Zap, totals.errors, 1_000),
        achievement("Backseat Driver", "Interrupt an agent 100 times", Icon::OctagonX, totals.interrupts, 100),
        achievement("Sailor", "Swear at an agent 100 times", Icon::MessageSquare, totals.swears, 100),
        achievement("Spared by the Robots", "Say please or thanks 100 times", Icon::Heart, totals.thanks, 100),
    ];
    list.sort_by(|a, b| b.progress().total_cmp(&a.progress()));
    Ok(list)
}
