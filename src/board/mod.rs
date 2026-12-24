//! The board: which widgets are on it, where they sit and how that is saved.

mod layout;
mod widget;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use layout::{Area, settle};
pub use widget::{Stat, Widget};

pub const COLUMNS: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub areas: Vec<Area>,
    /// `None` follows the system.
    pub dark: Option<bool>,
    #[serde(skip)]
    path: PathBuf,
}

impl Board {
    pub fn load(folder: &Path) -> Self {
        let path = folder.join("board.json");
        let saved = std::fs::read(&path).ok().and_then(|file| serde_json::from_slice::<Self>(&file).ok());
        let mut board = saved.unwrap_or_else(|| Self { areas: standard(), dark: None, path: PathBuf::new() });
        // A widget this version does not know would leave a hole.
        board.areas.retain(|area| Widget::from_id(&area.id).is_some());
        settle(&mut board.areas, None);
        board.path = path;
        board
    }

    pub fn save(&self) {
        let saved = serde_json::to_vec_pretty(self).map(|json| std::fs::write(&self.path, json));
        if let Ok(Err(error)) = saved {
            eprintln!("cannot save the board: {error}");
        }
    }

    pub fn has(&self, widget: Widget) -> bool {
        self.areas.iter().any(|area| area.id == widget.id())
    }

    /// Adds a missing widget under everything else, removes a present one.
    pub fn toggle(&mut self, widget: Widget) {
        if self.has(widget) {
            self.areas.retain(|area| area.id != widget.id());
        } else {
            let bottom = self.areas.iter().map(Area::bottom).max().unwrap_or_default();
            self.areas.push(widget.area(0, bottom));
        }
        settle(&mut self.areas, None);
    }

    pub fn reset(&mut self) {
        self.areas = standard();
    }
}

fn standard() -> Vec<Area> {
    vec![
        Widget::Calendar.area(0, 0),
        Widget::Stat(Stat::Lines).area(0, 9),
        Widget::Stat(Stat::Prompts).area(3, 9),
        Widget::Stat(Stat::Tokens).area(6, 9),
        Widget::Stat(Stat::Shipped).area(9, 9),
        Widget::Activity.area(0, 13),
        Widget::Agents.area(8, 13),
        Widget::Stat(Stat::Sessions).area(0, 23),
        Widget::Stat(Stat::AgentHours).area(3, 23),
        Widget::Stat(Stat::Parallel).area(6, 23),
        Widget::Stat(Stat::Streak).area(9, 23),
        Widget::Achievements.area(0, 27),
        Widget::Recent.area(8, 27),
        Widget::Languages.area(0, 41),
        Widget::Projects.area(4, 41),
        Widget::Models.area(8, 41),
        Widget::Hours.area(0, 51),
        Widget::Perspective.area(6, 51),
        Widget::Manners.area(9, 51),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_survives_a_restart_and_widgets_toggle() {
        let folder = tempfile::tempdir().unwrap();
        let mut board = Board::load(folder.path());
        board.toggle(Widget::Hours);
        board.dark = Some(true);
        board.save();
        let mut again = Board::load(folder.path());
        assert!(!again.has(Widget::Hours) && again.has(Widget::Calendar) && again.dark == Some(true));
        again.toggle(Widget::Hours);
        assert!(again.has(Widget::Hours));
    }

    #[test]
    fn every_widget_has_its_own_id() {
        for widget in Widget::ALL {
            assert_eq!(Widget::from_id(widget.id()), Some(widget));
        }
    }
}
