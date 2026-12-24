//! A made-up year of work, for screenshots that give nothing away.

use anyhow::Result;
use chrono::{Datelike, Local};

use crate::archive::{Agent, Archive, Batch, Event, Kind};

const PROJECTS: [&str; 6] = ["pixel-garden", "tide-api", "moon-notes", "paper-boat", "dotfiles", "tiny-synth"];
const LANGUAGES: [&str; 8] = ["Rust", "TypeScript", "Go", "Python", "Swift", "Markdown", "SQL", "CSS"];
const TITLES: [&str; 8] = [
    "Add offline mode",
    "Fix flaky login test",
    "Redesign settings screen",
    "Speed up cold start",
    "Migrate to new API",
    "Write onboarding docs",
    "Refactor audio engine",
    "Investigate memory leak",
];
const AGENTS: [(Agent, &str); 10] = [
    (Agent::Claude, "claude-opus-5-6"),
    (Agent::Claude, "claude-opus-5-6"),
    (Agent::Claude, "claude-sonnet-5-6"),
    (Agent::Claude, "claude-haiku-5-5"),
    (Agent::Codex, "gpt-6-astra"),
    (Agent::Codex, "gpt-6-astra"),
    (Agent::OpenCode, "qwen-3.6"),
    (Agent::Junie, "claude-sonnet-5-6"),
    (Agent::JetBrains, "gpt-6-luna"),
    (Agent::Air, "claude-opus-5-6"),
];

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.roll(items.len() as u64) as usize]
    }
}

/// Fills an empty archive.
pub fn fill(archive: &mut Archive) -> Result<()> {
    let mut dice = Dice(0x5EED_CAFE_F00D);
    let mut batch = Batch::default();
    let now = Local::now();
    for ago in 0..365u64 {
        let day = now - chrono::Days::new(ago);
        let weekend = day.weekday().number_from_monday() > 5;
        // Work picks up over the year, with quiet weekends and a few days off.
        let busy = if weekend { 1 } else { 3 + (365 - ago) / 90 };
        if ago > 11 && dice.roll(if weekend { 2 } else { 9 }) == 0 {
            continue;
        }
        for index in 0..1 + dice.roll(busy) {
            let start = day.timestamp() - day.timestamp().rem_euclid(86_400) + (4 + dice.roll(14)) as i64 * 3600;
            session(&mut dice, &mut batch, format!("{ago}-{index}"), start.min(now.timestamp() - 7200));
        }
    }
    archive.save(&batch)
}

fn session(dice: &mut Dice, batch: &mut Batch, id: String, start: i64) {
    let (agent, model) = dice.pick(&AGENTS);
    let project = dice.pick(&PROJECTS);
    batch.titles.push((id.clone(), dice.pick(&TITLES).to_string()));
    let mut at = start;
    let mut push = |kind: Kind, at: i64, change: &dyn Fn(Event) -> Event| {
        let key = format!("{id}:{}", batch.events.len());
        batch.events.push(change(Event::new(key, agent, kind, at, &id, project)));
    };
    for _ in 0..2 + dice.roll(9) {
        at += 40 + dice.roll(200) as i64;
        push(Kind::Prompt, at, &|event| event);
        let (tokens, output) = (400_000 + dice.roll(4_000_000) as i64, 2_000 + dice.roll(20_000) as i64);
        push(Kind::Reply, at + 20, &|event| event.named(model).usage(tokens, output));
        for _ in 0..dice.roll(4) {
            let language = LANGUAGES[(dice.roll(8) * dice.roll(8) / 8) as usize];
            let (added, removed) = (dice.roll(140) as i64, dice.roll(45) as i64);
            push(Kind::Tool, at + 40, &|event| event.named("Edit"));
            push(Kind::Edit, at + 40, &|event| event.named(language).lines(added, removed));
        }
        match dice.roll(12) {
            0..=2 => push(Kind::Ship, at + 60, &|event| event.named("commit")),
            3..=4 => push(Kind::Ship, at + 60, &|event| event.named("push")),
            5 => push(Kind::Ship, at + 60, &|event| event.named("pr")),
            6 => push(Kind::Error, at + 60, &|event| event),
            7 => push(Kind::Swear, at, &|event| event.lines(1, 0)),
            8 | 9 => push(Kind::Thanks, at, &|event| event.lines(1, 0)),
            10 => push(Kind::Interrupt, at + 60, &|event| event),
            _ => {}
        }
    }
}
