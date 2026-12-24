#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Agent {
    Claude,
    Codex,
    OpenCode,
    Junie,
    JetBrains,
    Air,
    Copilot,
}

impl Agent {
    pub const ALL: [Agent; 7] = [Self::Claude, Self::Codex, Self::OpenCode, Self::Junie, Self::JetBrains, Self::Air, Self::Copilot];

    pub fn code(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::OpenCode => "opencode",
            Self::Junie => "junie",
            Self::JetBrains => "jetbrains",
            Self::Air => "air",
            Self::Copilot => "copilot",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::OpenCode => "OpenCode",
            Self::Junie => "Junie",
            Self::JetBrains => "JetBrains AI",
            Self::Air => "Air",
            Self::Copilot => "Copilot CLI",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|agent| agent.code() == code)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A session that left no prompts behind.
    Session,
    Prompt,
    Reply,
    Edit,
    Tool,
    Error,
    Interrupt,
    /// A commit, a push or a pull request.
    Ship,
    Swear,
    Thanks,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Prompt => "prompt",
            Self::Reply => "reply",
            Self::Edit => "edit",
            Self::Tool => "tool",
            Self::Error => "error",
            Self::Interrupt => "interrupt",
            Self::Ship => "ship",
            Self::Swear => "swear",
            Self::Thanks => "thanks",
        }
    }
}

/// One countable thing an agent did. Prompt texts and code never get here.
#[derive(Clone, Debug)]
pub struct Event {
    pub key: String,
    pub agent: Agent,
    pub kind: Kind,
    pub at: i64,
    pub session: String,
    pub project: String,
    /// A model, a language, a tool or the kind of shipment.
    pub name: String,
    pub added: i64,
    pub removed: i64,
    pub tokens: i64,
    pub output: i64,
}

impl Event {
    pub fn new(key: impl Into<String>, agent: Agent, kind: Kind, at: i64, session: &str, project: &str) -> Self {
        Self {
            key: key.into(),
            agent,
            kind,
            at,
            session: session.to_string(),
            project: project.to_string(),
            name: String::new(),
            added: 0,
            removed: 0,
            tokens: 0,
            output: 0,
        }
    }

    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn lines(mut self, added: i64, removed: i64) -> Self {
        self.added = added;
        self.removed = removed;
        self
    }

    pub fn usage(mut self, tokens: i64, output: i64) -> Self {
        self.tokens = tokens;
        self.output = output;
        self
    }
}
