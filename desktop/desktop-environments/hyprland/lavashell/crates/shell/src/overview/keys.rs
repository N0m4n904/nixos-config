// SPDX-License-Identifier: GPL-3.0-only
use super::selection::{Section, Selection, Shapes, Step};
use super::{Opener, app_grid, window_results};
use crate::window_commands::WindowCommand;
use lavashell::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chosen {
    pub query: String,
    pub selection: Selection,
}

#[derive(Clone)]
pub struct Scrolls {
    pub apps: ScrollState,
    pub windows: ScrollState,
}

#[derive(Clone)]
pub struct OverviewKeys {
    pub shapes: Shapes,
    pub selection: Option<Selection>,
    pub selected: Option<WindowCommand>,
    pub query: String,
    pub chosen: State<Option<Chosen>>,
    pub scrolls: Scrolls,
    pub opener: Opener,
}

impl OverviewKeys {
    pub fn press(&self, input: &InputEvent) -> bool {
        let InputEvent::Key { key, .. } = *input else {
            return false;
        };
        let step = match key {
            Key::Left => Step::Left,
            Key::Right => Step::Right,
            Key::Up => Step::Up,
            Key::Down => Step::Down,
            Key::Tab => Step::OtherSection,
            Key::Enter => return self.open_selected(),
            _ => return false,
        };
        let Some(selection) = self.shapes.moved(self.selection, step) else {
            return false;
        };
        self.chosen.set(Some(Chosen {
            query: self.query.clone(),
            selection,
        }));
        self.reveal(selection);
        true
    }

    fn open_selected(&self) -> bool {
        (self.selected.clone())
            .map(|command| self.opener.open(command))
            .is_some()
    }

    fn reveal(&self, selection: Selection) {
        let (scroll, span) = match selection.section {
            Section::Apps => (
                &self.scrolls.apps,
                app_grid::row_span(selection.index, self.shapes.apps.columns),
            ),
            Section::Windows => (
                &self.scrolls.windows,
                window_results::span_of(selection.index),
            ),
        };
        if let Some((start, end)) = span {
            scroll.reveal(start, end);
        }
    }
}
