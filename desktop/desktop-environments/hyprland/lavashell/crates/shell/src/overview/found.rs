// SPDX-License-Identifier: GPL-3.0-only
use super::selection::{Section, Selection};
use super::shown::{ShownApp, ShownWindow};
use crate::window_commands::WindowCommand;
use hyprland_shell_data::apps::search::{self, SearchText};

pub struct Found<'a> {
    pub windows: Vec<&'a ShownWindow>,
    pub apps: Vec<&'a ShownApp>,
}

impl<'a> Found<'a> {
    pub fn of(
        apps: &'a [ShownApp],
        windows: &'a [ShownWindow],
        text: Option<&SearchText>,
        output: Option<&str>,
    ) -> Self {
        let Some(text) = text else {
            let mut placed: Vec<_> = (windows.iter())
                .filter_map(|window| Some((window.area_on(output)?, window)))
                .collect();
            placed.sort_by(|(one, _), (other, _)| {
                (one.x.get().total_cmp(&other.x.get())).then(one.y.get().total_cmp(&other.y.get()))
            });
            return Self {
                windows: placed.into_iter().map(|(_, window)| window).collect(),
                apps: apps.iter().collect(),
            };
        };
        let mut matched: Vec<_> = (windows.iter())
            .filter_map(|window| {
                let kind = text.match_kind(&window.title, [window.app_name.as_str()])?;
                Some((kind, window))
            })
            .collect();
        matched.sort_by_key(|(kind, _)| *kind);
        Self {
            windows: matched.into_iter().map(|(_, window)| window).collect(),
            apps: search::search(apps, text),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty() && self.apps.is_empty()
    }

    pub fn command(&self, selection: Selection) -> Option<WindowCommand> {
        match selection.section {
            Section::Windows => (self.windows.get(selection.index))
                .map(|window| WindowCommand::BringToFront(window.address)),
            Section::Apps => (self.apps.get(selection.index))
                .map(|shown| WindowCommand::Launch(shown.app.id.clone())),
        }
    }
}

#[cfg(test)]
mod tests;
