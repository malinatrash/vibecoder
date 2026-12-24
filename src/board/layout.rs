//! The grid behind the board: cards never overlap and leave no holes above them.

use serde::{Deserialize, Serialize};

use super::COLUMNS;

/// Where a widget sits, in grid cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub id: String,
    pub col: usize,
    pub row: usize,
    pub col_span: usize,
    pub row_span: usize,
}

impl Area {
    pub fn bottom(&self) -> usize {
        self.row + self.row_span
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.col < other.col + other.col_span
            && other.col < self.col + self.col_span
            && self.row < other.bottom()
            && other.row < self.bottom()
    }
}

/// Puts every card as high as it goes. `held` is under the pointer, so it wins a shared row.
pub fn settle(areas: &mut [Area], held: Option<&str>) {
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by_key(|index| {
        let area = &areas[*index];
        (area.row, held != Some(area.id.as_str()), area.col)
    });
    for (position, index) in order.iter().enumerate() {
        let mut area = areas[*index].clone();
        area.col_span = area.col_span.clamp(1, COLUMNS);
        area.col = area.col.min(COLUMNS - area.col_span);
        let settled = &order[..position];
        let blocked = |area: &Area| settled.iter().map(|other| &areas[*other]).filter(|other| area.overlaps(other)).map(Area::bottom).max();
        while let Some(bottom) = blocked(&area) {
            area.row = bottom;
        }
        while area.row > 0 && blocked(&Area { row: area.row - 1, ..area.clone() }).is_none() {
            area.row -= 1;
        }
        areas[*index] = area;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(id: &str, col: usize, row: usize, col_span: usize, row_span: usize) -> Area {
        Area { id: id.into(), col, row, col_span, row_span }
    }

    fn places(areas: &[Area]) -> Vec<(usize, usize)> {
        areas.iter().map(|area| (area.col, area.row)).collect()
    }

    #[test]
    fn a_held_card_takes_the_row_and_pushes_the_rest_down() {
        let mut areas = [area("a", 0, 0, 6, 4), area("b", 6, 0, 6, 4), area("c", 0, 0, 12, 3)];
        settle(&mut areas, Some("c"));
        assert_eq!(places(&areas), [(0, 3), (6, 3), (0, 0)]);
    }

    #[test]
    fn holes_close_and_nothing_leaves_the_board() {
        let mut areas = [area("a", 0, 9, 4, 4), area("b", 11, 2, 4, 4), area("c", 0, 40, 12, 2)];
        settle(&mut areas, None);
        assert_eq!(places(&areas), [(0, 0), (8, 0), (0, 4)]);
        let overlaps = |a: usize, b: usize| areas[a].overlaps(&areas[b]);
        assert!(!overlaps(0, 1) && !overlaps(0, 2) && !overlaps(1, 2));
    }
}
