//! Everything the dashboard shows, computed from the archive.

mod achievements;
mod rhythm;

use std::collections::BTreeMap;

use anyhow::Result;
use chrono::{Days, Local, NaiveDate, NaiveTime};
use rusqlite::{Connection, Row};

use crate::archive::Agent;

pub use achievements::Achievement;
pub use rhythm::Rhythm;

/// The span and the agent every widget is scoped to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Filter {
    pub period: Period,
    pub agent: Option<Agent>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Period {
    Week,
    Month,
    Quarter,
    Year,
    #[default]
    All,
    Day(NaiveDate),
}

impl Period {
    fn range(self) -> (NaiveDate, NaiveDate) {
        let today = Local::now().date_naive();
        let back = |days: u64| (today - Days::new(days - 1), today);
        match self {
            Self::Week => back(7),
            Self::Month => back(30),
            Self::Quarter => back(90),
            Self::Year => back(365),
            Self::All => (NaiveDate::default(), today),
            Self::Day(day) => (day, day),
        }
    }
}

impl Filter {
    /// A WHERE clause over `event`. Every value in it is ours, never user text.
    fn clause(self) -> String {
        let (from, to) = self.period.range();
        format!("at BETWEEN {} AND {} AND {}", midnight(from), midnight(to + Days::new(1)) - 1, self.agent_clause())
    }

    fn agent_clause(self) -> String {
        self.agent.map_or("1".into(), |agent| format!("agent = '{}'", agent.code()))
    }
}

fn midnight(day: NaiveDate) -> i64 {
    let midnight = day.and_time(NaiveTime::MIN);
    midnight.and_local_timezone(Local).earliest().map_or(midnight.and_utc().timestamp(), |at| at.timestamp())
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    pub sessions: i64,
    pub prompts: i64,
    pub added: i64,
    pub removed: i64,
    pub tokens: i64,
    pub output: i64,
    pub tools: i64,
    pub errors: i64,
    pub interrupts: i64,
    pub commits: i64,
    pub pushes: i64,
    pub pull_requests: i64,
    pub swears: i64,
    pub thanks: i64,
    pub projects: i64,
}

impl Totals {
    pub fn ships(&self) -> i64 {
        self.commits + self.pushes + self.pull_requests
    }
}

/// A named slice of the totals: an agent, a project, a model or a language.
#[derive(Clone, Debug)]
pub struct Share {
    pub name: String,
    pub value: i64,
    pub detail: i64,
}

#[derive(Clone, Debug)]
pub struct AgentShare {
    pub agent: Agent,
    pub totals: Totals,
}

#[derive(Clone, Debug)]
pub struct Recent {
    pub agent: Agent,
    pub title: String,
    pub project: String,
    pub at: i64,
    pub prompts: i64,
    pub added: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub totals: Totals,
    /// Day by day over the whole archive: the calendar ignores the period.
    pub days: BTreeMap<NaiveDate, Totals>,
    /// The period actually covered by data, for charts over time.
    pub range: Option<(NaiveDate, NaiveDate)>,
    pub agents: Vec<AgentShare>,
    pub languages: Vec<Share>,
    pub models: Vec<Share>,
    pub projects: Vec<Share>,
    pub hours: [i64; 24],
    pub rhythm: Rhythm,
    pub recent: Vec<Recent>,
    pub achievements: Vec<Achievement>,
}

const TOTALS: &str = "
    count(DISTINCT CASE WHEN kind IN ('session', 'prompt') THEN session END),
    coalesce(sum(kind = 'prompt'), 0),
    coalesce(sum(CASE WHEN kind = 'edit' THEN added END), 0),
    coalesce(sum(removed), 0),
    coalesce(sum(tokens), 0),
    coalesce(sum(output), 0),
    coalesce(sum(kind = 'tool'), 0),
    coalesce(sum(kind = 'error'), 0),
    coalesce(sum(kind = 'interrupt'), 0),
    coalesce(sum(kind = 'ship' AND name = 'commit'), 0),
    coalesce(sum(kind = 'ship' AND name = 'push'), 0),
    coalesce(sum(kind = 'ship' AND name = 'pr'), 0),
    coalesce(sum(CASE WHEN kind = 'swear' THEN added END), 0),
    coalesce(sum(CASE WHEN kind = 'thanks' THEN added END), 0),
    count(DISTINCT project)";

impl Totals {
    fn read(row: &Row, first: usize) -> rusqlite::Result<Self> {
        let at = |index: usize| row.get(first + index);
        Ok(Self {
            sessions: at(0)?,
            prompts: at(1)?,
            added: at(2)?,
            removed: at(3)?,
            tokens: at(4)?,
            output: at(5)?,
            tools: at(6)?,
            errors: at(7)?,
            interrupts: at(8)?,
            commits: at(9)?,
            pushes: at(10)?,
            pull_requests: at(11)?,
            swears: at(12)?,
            thanks: at(13)?,
            projects: at(14)?,
        })
    }
}

impl Snapshot {
    pub fn load(db: &Connection, filter: Filter) -> Result<Self> {
        let clause = filter.clause();
        let days = days(db, filter)?;
        let (from, to) = filter.period.range();
        let first = days.range(from..=to).next().map(|(day, _)| *day);
        let share = |name: &str, value: &str, detail: &str, kind: &str| {
            shares(
                db,
                &format!(
                    "SELECT {name}, {value} AS value, {detail} FROM event WHERE {kind} AND {clause} GROUP BY 1 HAVING value > 0 ORDER BY 2 DESC"
                ),
            )
        };
        Ok(Self {
            totals: db.query_row(&format!("SELECT {TOTALS} FROM event WHERE {clause}"), [], |row| Totals::read(row, 0))?,
            range: first.map(|first| (first.max(from), to)),
            agents: agents(db, &clause)?,
            languages: share("name", "sum(added)", "sum(removed)", "kind = 'edit' AND name != 'Other'")?,
            models: share("name", "sum(tokens)", "sum(output)", "kind = 'reply' AND name != ''")?,
            projects: share("project", "sum(CASE WHEN kind = 'edit' THEN added ELSE 0 END)", "sum(kind = 'prompt')", "1")?,
            hours: hours(db, &clause)?,
            rhythm: Rhythm::load(db, &clause, &days)?,
            recent: recent(db, &clause)?,
            achievements: achievements::load(db)?,
            days,
        })
    }
}

fn days(db: &Connection, filter: Filter) -> Result<BTreeMap<NaiveDate, Totals>> {
    let sql =
        format!("SELECT date(at, 'unixepoch', 'localtime'), {TOTALS} FROM event WHERE at > 0 AND {} GROUP BY 1", filter.agent_clause());
    let mut query = db.prepare(&sql)?;
    let rows = query.query_map([], |row| Ok((row.get::<_, String>(0)?, Totals::read(row, 1)?)))?;
    Ok(rows.flatten().filter_map(|(day, totals)| Some((day.parse().ok()?, totals))).collect())
}

fn agents(db: &Connection, clause: &str) -> Result<Vec<AgentShare>> {
    let mut query = db.prepare(&format!("SELECT agent, {TOTALS} FROM event WHERE {clause} GROUP BY 1 ORDER BY 2 DESC"))?;
    let rows = query.query_map([], |row| Ok((row.get::<_, String>(0)?, Totals::read(row, 1)?)))?;
    Ok(rows.flatten().filter_map(|(code, totals)| Some(AgentShare { agent: Agent::from_code(&code)?, totals })).collect())
}

fn shares(db: &Connection, sql: &str) -> Result<Vec<Share>> {
    let mut query = db.prepare(sql)?;
    let rows = query.query_map([], |row| Ok(Share { name: row.get(0)?, value: row.get(1)?, detail: row.get(2)? }))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn hours(db: &Connection, clause: &str) -> Result<[i64; 24]> {
    let mut hours = [0; 24];
    let sql = format!(
        "SELECT CAST(strftime('%H', at, 'unixepoch', 'localtime') AS INTEGER), count(*) FROM event WHERE kind = 'prompt' AND {clause} GROUP BY 1"
    );
    let mut query = db.prepare(&sql)?;
    for (hour, count) in query.query_map([], |row| Ok((row.get::<_, usize>(0)?, row.get(1)?)))?.flatten() {
        hours[hour] = count;
    }
    Ok(hours)
}

fn recent(db: &Connection, clause: &str) -> Result<Vec<Recent>> {
    let mut query = db.prepare(&format!(
        "SELECT agent, coalesce(session.title, ''), max(project), max(at) AS last,
            sum(kind = 'prompt'), sum(CASE WHEN kind = 'edit' THEN added ELSE 0 END)
        FROM event LEFT JOIN session ON session.id = event.session
        WHERE {clause} GROUP BY event.session, agent HAVING sum(kind IN ('prompt', 'session')) > 0 ORDER BY last DESC LIMIT 50"
    ))?;
    let rows = query.query_map([], |row| {
        Ok(Recent {
            agent: Agent::from_code(&row.get::<_, String>(0)?).unwrap_or(Agent::Claude),
            title: row.get(1)?,
            project: row.get(2)?,
            at: row.get(3)?,
            prompts: row.get(4)?,
            added: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{Archive, Batch, Event, Kind};

    #[test]
    fn a_filter_scopes_totals_but_not_the_calendar() {
        let now = Local::now().timestamp();
        let events = vec![
            Event::new("1", Agent::Claude, Kind::Prompt, now, "a", "app"),
            Event::new("2", Agent::Claude, Kind::Edit, now, "a", "app").named("Rust").lines(10, 2),
            Event::new("3", Agent::Codex, Kind::Prompt, now - 40 * 86_400, "b", "api"),
        ];
        let mut archive = Archive::in_memory().unwrap();
        archive.save(&Batch { events, ..Batch::default() }).unwrap();
        let month = Snapshot::load(archive.connection(), Filter { period: Period::Month, agent: None }).unwrap();
        assert_eq!((month.totals.prompts, month.totals.sessions, month.totals.added, month.totals.removed), (1, 1, 10, 2));
        assert_eq!(month.days.len(), 2);
        let codex = Snapshot::load(archive.connection(), Filter { period: Period::All, agent: Some(Agent::Codex) }).unwrap();
        assert_eq!((codex.totals.prompts, codex.days.len()), (1, 1));
    }
}
