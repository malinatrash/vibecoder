use gpui_kit::assets::IconName;
use gpui_kit::component::grid_layout::GridArea;

use super::COLUMNS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Widget {
    Calendar,
    Activity,
    Agents,
    Languages,
    Projects,
    Models,
    Hours,
    Achievements,
    Recent,
    Perspective,
    Manners,
    Stat(Stat),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Lines,
    Prompts,
    Tokens,
    Shipped,
    Sessions,
    AgentHours,
    Parallel,
    Streak,
}

impl Widget {
    pub const ALL: [Widget; 19] = [
        Self::Calendar,
        Self::Activity,
        Self::Agents,
        Self::Languages,
        Self::Projects,
        Self::Models,
        Self::Hours,
        Self::Achievements,
        Self::Recent,
        Self::Perspective,
        Self::Manners,
        Self::Stat(Stat::Lines),
        Self::Stat(Stat::Prompts),
        Self::Stat(Stat::Tokens),
        Self::Stat(Stat::Shipped),
        Self::Stat(Stat::Sessions),
        Self::Stat(Stat::AgentHours),
        Self::Stat(Stat::Parallel),
        Self::Stat(Stat::Streak),
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Calendar => "calendar",
            Self::Activity => "activity",
            Self::Agents => "agents",
            Self::Languages => "languages",
            Self::Projects => "projects",
            Self::Models => "models",
            Self::Hours => "hours",
            Self::Achievements => "achievements",
            Self::Recent => "recent",
            Self::Perspective => "perspective",
            Self::Manners => "manners",
            Self::Stat(Stat::Lines) => "stat-lines",
            Self::Stat(Stat::Prompts) => "stat-prompts",
            Self::Stat(Stat::Tokens) => "stat-tokens",
            Self::Stat(Stat::Shipped) => "stat-shipped",
            Self::Stat(Stat::Sessions) => "stat-sessions",
            Self::Stat(Stat::AgentHours) => "stat-agent-hours",
            Self::Stat(Stat::Parallel) => "stat-parallel",
            Self::Stat(Stat::Streak) => "stat-streak",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|widget| widget.id() == id)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Calendar => "Activity calendar",
            Self::Activity => "Over time",
            Self::Agents => "Agents",
            Self::Languages => "Languages",
            Self::Projects => "Projects",
            Self::Models => "Models",
            Self::Hours => "Time of day",
            Self::Achievements => "Achievements",
            Self::Recent => "Recent sessions",
            Self::Perspective => "In perspective",
            Self::Manners => "Manners",
            Self::Stat(Stat::Lines) => "Lines written",
            Self::Stat(Stat::Prompts) => "Prompts",
            Self::Stat(Stat::Tokens) => "Tokens",
            Self::Stat(Stat::Shipped) => "Shipped",
            Self::Stat(Stat::Sessions) => "Sessions",
            Self::Stat(Stat::AgentHours) => "Agent hours",
            Self::Stat(Stat::Parallel) => "Peak in parallel",
            Self::Stat(Stat::Streak) => "Streak",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Calendar => IconName::CalendarDays,
            Self::Activity => IconName::ChartArea,
            Self::Agents => IconName::Bot,
            Self::Languages => IconName::Languages,
            Self::Projects => IconName::Folder,
            Self::Models => IconName::Brain,
            Self::Hours => IconName::Clock,
            Self::Achievements => IconName::Trophy,
            Self::Recent => IconName::MessageSquare,
            Self::Perspective => IconName::Printer,
            Self::Manners => IconName::Heart,
            Self::Stat(Stat::Lines) => IconName::CodeXml,
            Self::Stat(Stat::Prompts) => IconName::Terminal,
            Self::Stat(Stat::Tokens) => IconName::Coins,
            Self::Stat(Stat::Shipped) => IconName::Rocket,
            Self::Stat(Stat::Sessions) => IconName::MessageSquare,
            Self::Stat(Stat::AgentHours) => IconName::Timer,
            Self::Stat(Stat::Parallel) => IconName::Layers,
            Self::Stat(Stat::Streak) => IconName::Flame,
        }
    }

    pub fn area(self, col: usize, row: usize) -> GridArea {
        let ((width, height), (min_width, min_height)) = match self {
            Self::Calendar => ((COLUMNS, 9), (8, 8)),
            Self::Activity => ((8, 10), (4, 6)),
            Self::Agents | Self::Languages | Self::Projects | Self::Models => ((4, 10), (3, 5)),
            Self::Hours => ((6, 8), (4, 6)),
            Self::Achievements => ((8, 14), (4, 6)),
            Self::Recent => ((4, 14), (3, 5)),
            Self::Perspective | Self::Manners => ((3, 8), (3, 8)),
            Self::Stat(_) => ((3, 4), (2, 4)),
        };
        GridArea::new(self.id()).col(col).row(row).col_span(width).row_span(height).min_span(min_width, min_height)
    }
}
