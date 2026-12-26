// SPDX-License-Identifier: GPL-3.0-only
use super::spread::{RowStep, Spread};
use std::num::NonZeroUsize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Windows,
    Apps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub section: Section,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Left,
    Right,
    Up,
    Down,
    OtherSection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub count: usize,
    pub columns: NonZeroUsize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WindowsShape {
    SpreadAboveApps(Spread),
    Strip { count: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shapes {
    pub windows: WindowsShape,
    pub apps: Grid,
}

impl Section {
    fn other(self) -> Self {
        match self {
            Self::Windows => Self::Apps,
            Self::Apps => Self::Windows,
        }
    }
}

impl WindowsShape {
    fn count(&self) -> usize {
        match self {
            Self::SpreadAboveApps(spread) => spread.count(),
            Self::Strip { count } => *count,
        }
    }

    fn moved(&self, index: usize, step: Step) -> usize {
        match (self, step) {
            (_, Step::Left) => index.saturating_sub(1),
            (_, Step::Right) => (index + 1).min(self.count().saturating_sub(1)),
            (Self::SpreadAboveApps(spread), Step::Up) => {
                spread.beside_row(index, RowStep::Up).unwrap_or(index)
            }
            (Self::SpreadAboveApps(spread), Step::Down) => {
                spread.beside_row(index, RowStep::Down).unwrap_or(index)
            }
            (Self::Strip { .. }, Step::Up | Step::Down) | (_, Step::OtherSection) => index,
        }
    }
}

impl Grid {
    fn moved(self, index: usize, step: Step) -> usize {
        let columns = self.columns.get();
        let last = self.count.saturating_sub(1);
        match step {
            Step::Left => index.saturating_sub(1),
            Step::Right => (index + 1).min(last),
            Step::Up => index.checked_sub(columns).unwrap_or(index),
            Step::Down if index / columns < last / columns => (index + columns).min(last),
            Step::Down | Step::OtherSection => index,
        }
    }
}

impl Shapes {
    pub fn resolve(&self, chosen: Option<Selection>) -> Option<Selection> {
        (chosen.filter(|chosen| self.contains(*chosen))).or_else(|| match self.windows {
            WindowsShape::SpreadAboveApps(_) => self.first_of(Section::Windows),
            WindowsShape::Strip { .. } => self.first(),
        })
    }

    pub fn moved(&self, from: Option<Selection>, step: Step) -> Option<Selection> {
        let Some(from) = from else {
            return self.first();
        };
        if step == Step::OtherSection {
            return self.first_of(from.section.other()).or(Some(from));
        }
        let moved = Selection {
            index: self.moved_within(from, step),
            ..from
        };
        let beyond = (moved == from)
            .then(|| self.section_beyond(from.section, step))
            .flatten();
        (beyond.and_then(|section| self.first_of(section))).or(Some(moved))
    }

    fn moved_within(&self, from: Selection, step: Step) -> usize {
        match from.section {
            Section::Windows => self.windows.moved(from.index, step),
            Section::Apps => self.apps.moved(from.index, step),
        }
    }

    fn section_beyond(&self, section: Section, step: Step) -> Option<Section> {
        match (&self.windows, section, step) {
            (WindowsShape::SpreadAboveApps(_), Section::Windows, Step::Down) => Some(Section::Apps),
            (WindowsShape::SpreadAboveApps(_), Section::Apps, Step::Up) => Some(Section::Windows),
            _ => None,
        }
    }

    fn first(&self) -> Option<Selection> {
        self.first_of(Section::Apps)
            .or_else(|| self.first_of(Section::Windows))
    }

    fn first_of(&self, section: Section) -> Option<Selection> {
        (self.count(section) > 0).then_some(Selection { section, index: 0 })
    }

    fn contains(&self, selection: Selection) -> bool {
        selection.index < self.count(selection.section)
    }

    fn count(&self, section: Section) -> usize {
        match section {
            Section::Windows => self.windows.count(),
            Section::Apps => self.apps.count,
        }
    }
}

#[cfg(test)]
mod tests;
