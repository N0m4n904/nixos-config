// SPDX-License-Identifier: GPL-3.0-only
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
pub struct SectionShape {
    pub count: usize,
    pub columns: NonZeroUsize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shapes {
    pub windows: SectionShape,
    pub apps: SectionShape,
}

impl Section {
    fn other(self) -> Self {
        match self {
            Self::Windows => Self::Apps,
            Self::Apps => Self::Windows,
        }
    }
}

impl SectionShape {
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
    pub fn resolve(self, chosen: Option<Selection>, searching: bool) -> Option<Selection> {
        (chosen.filter(|chosen| self.contains(*chosen)))
            .or_else(|| searching.then(|| self.first()).flatten())
    }

    pub fn moved(self, from: Option<Selection>, step: Step) -> Option<Selection> {
        let Some(from) = from else {
            return self.first();
        };
        match step {
            Step::OtherSection => self.first_of(from.section.other()).or(Some(from)),
            _ => Some(Selection {
                index: self.shape(from.section).moved(from.index, step),
                ..from
            }),
        }
    }

    fn first(self) -> Option<Selection> {
        self.first_of(Section::Apps)
            .or_else(|| self.first_of(Section::Windows))
    }

    fn first_of(self, section: Section) -> Option<Selection> {
        (self.shape(section).count > 0).then_some(Selection { section, index: 0 })
    }

    fn contains(self, selection: Selection) -> bool {
        selection.index < self.shape(selection.section).count
    }

    fn shape(self, section: Section) -> SectionShape {
        match section {
            Section::Windows => self.windows,
            Section::Apps => self.apps,
        }
    }
}

#[cfg(test)]
mod tests;
