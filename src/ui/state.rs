use super::search::{Item, rank};

pub enum Nav {
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    NextGroup,
    PreviousGroup,
    Click(usize),
}

pub struct Palette<'a> {
    items: &'a [Item],
    rows: Vec<&'a Item>,
    pub selected: usize,
    pub offset: usize,
    size: usize,
    query: String,
}

impl<'a> Palette<'a> {
    pub fn new(items: &'a [Item], size: usize) -> Self {
        assert!(size > 0);
        Self {
            items,
            rows: rank(items, ""),
            selected: 0,
            offset: 0,
            size,
            query: String::new(),
        }
    }
    pub fn filter(&mut self, query: String) -> bool {
        if query == self.query {
            return false;
        }
        self.rows = rank(self.items, &query);
        self.selected = 0;
        self.offset = 0;
        self.query = query;
        true
    }
    pub fn visible(&self) -> &[&'a Item] {
        &self.rows[self.offset..(self.offset + self.size).min(self.rows.len())]
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn navigate(&mut self, nav: Nav) -> bool {
        use Nav::*;
        if self.rows.is_empty() {
            return false;
        }
        let last = self.rows.len() - 1;
        let old = self.selected;
        let current = &self.rows[old].group;
        self.selected = match nav {
            Up => old.saturating_sub(1),
            Down => (old + 1).min(last),
            PageUp => old.saturating_sub(self.size),
            PageDown => (old + self.size).min(last),
            First => 0,
            Last => last,
            Click(i) if i < self.visible().len() => self.offset + i,
            Click(_) => old,
            NextGroup => ((old + 1)..=last)
                .find(|&i| self.rows[i].group != *current)
                .unwrap_or(0),
            PreviousGroup => {
                let end = (0..old)
                    .rev()
                    .find(|&i| self.rows[i].group != *current)
                    .unwrap_or(last);
                (0..=end)
                    .rev()
                    .find(|&i| self.rows[i].group != self.rows[end].group)
                    .map_or(0, |i| i + 1)
            }
        };
        if self.selected == old {
            return false;
        }
        if matches!(nav, NextGroup | PreviousGroup) {
            self.offset = self.selected.min(self.rows.len().saturating_sub(self.size));
        } else {
            self.offset = self
                .offset
                .min(self.selected)
                .max((self.selected + 1).saturating_sub(self.size));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Nav::*, *};
    use crate::ui::{load, search::items};
    use std::path::Path;
    #[test]
    fn navigation_and_filtering() {
        let data = load(Path::new("docs/catalog.example.json")).unwrap();
        let data = items(&data);
        let mut state = Palette::new(&data, 2);
        assert!(!state.navigate(Up));
        assert!(state.navigate(Click(1)));
        assert_eq!(state.offset, 0);
        assert!(state.navigate(Down));
        assert_eq!(state.offset, 1);
        assert!(state.navigate(PageUp));
        assert_eq!(state.selected, 0);
        assert!(state.navigate(PageDown));
        assert_eq!(state.selected, 2);
        assert!(state.navigate(Last));
        assert!(!state.navigate(Down));
        assert!(state.navigate(First));
        assert!(state.navigate(PreviousGroup));
        assert_eq!(state.selected, 3);
        assert!(state.navigate(NextGroup));
        assert_eq!(state.selected, 0);
        assert!(state.filter("no matches whatsoever".into()));
        assert_eq!(state.len(), 0);
        assert!(!state.navigate(Down));
        assert!(state.filter("flscrn".into()));
        assert_eq!(state.len(), 1);
        assert_eq!(state.visible()[0].caps, ["Super", "F"]);
    }

    #[test]
    fn groups_wrap_and_start_at_the_first_match() {
        let data = crate::ui::json(
            r#"{"schema_version":1,"bindings":[
         {"app":"a","keys":["x"],"description":"One"},
         {"app":"a","keys":["y"],"description":"Two"},
         {"app":"b","keys":["a"],"description":"Two"},
         {"app":"b","keys":["b"],"description":"Three"}
        ]}"#,
        )
        .unwrap();
        let data = items(&data);
        let mut state = Palette::new(&data, 3);
        state.navigate(NextGroup);
        assert_eq!(state.selected, 2);
        state.navigate(Down);
        state.navigate(PreviousGroup);
        assert_eq!(state.selected, 0);
        state.navigate(PreviousGroup);
        assert_eq!(state.selected, 2);
        state.filter("two".into());
        assert_eq!((state.len(), state.selected, state.offset), (2, 0, 0));
    }
}
