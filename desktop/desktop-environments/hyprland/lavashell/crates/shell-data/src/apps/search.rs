// SPDX-License-Identifier: GPL-3.0-only
use super::App;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchText(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchKind {
    NameStart,
    WordStart,
    NameContains,
}

impl MatchKind {
    fn rank(self) -> u8 {
        match self {
            Self::NameStart => 0,
            Self::WordStart => 1,
            Self::NameContains => 2,
        }
    }
}

impl Ord for MatchKind {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank().cmp(&other.rank())
    }
}

impl PartialOrd for MatchKind {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl SearchText {
    #[must_use]
    pub fn new(typed: &str) -> Option<Self> {
        let trimmed = typed.trim();
        (!trimmed.is_empty()).then(|| Self(trimmed.to_lowercase()))
    }

    #[must_use]
    pub fn match_kind<'a>(
        &self,
        name: &str,
        described_by: impl IntoIterator<Item = &'a str>,
    ) -> Option<MatchKind> {
        let name = name.to_lowercase();
        if name.starts_with(&self.0) {
            Some(MatchKind::NameStart)
        } else if (described_by.into_iter()).any(|text| self.starts_a_word_of(text)) {
            Some(MatchKind::WordStart)
        } else {
            name.contains(&self.0).then_some(MatchKind::NameContains)
        }
    }

    fn starts_a_word_of(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        word_starts(&text).any(|start| text[start..].starts_with(&self.0))
    }
}

#[must_use]
pub fn search<'a, T: AsRef<App>>(apps: &'a [T], text: &SearchText) -> Vec<&'a T> {
    let mut found: Vec<(MatchKind, &T)> = (apps.iter())
        .filter_map(|shown| {
            let app = shown.as_ref();
            Some((text.match_kind(&app.name, app.descriptions())?, shown))
        })
        .collect();
    found.sort_by(|(kind, app), (other_kind, other)| {
        kind.cmp(other_kind)
            .then_with(|| by_name(app.as_ref(), other.as_ref()))
    });
    found.into_iter().map(|(_, app)| app).collect()
}

pub(super) fn by_name(app: &App, other: &App) -> Ordering {
    (app.name.to_lowercase().cmp(&other.name.to_lowercase()))
        .then_with(|| app.id.file_name().cmp(&other.id.file_name()))
}

impl AsRef<App> for App {
    fn as_ref(&self) -> &App {
        self
    }
}

impl App {
    fn descriptions(&self) -> impl Iterator<Item = &str> {
        (self.description.iter().chain(&self.keywords)).map(String::as_str)
    }
}

fn word_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    let mut after_word = false;
    text.char_indices().filter_map(move |(index, character)| {
        let starts = character.is_alphanumeric() && !after_word;
        after_word = character.is_alphanumeric();
        starts.then_some(index)
    })
}

#[cfg(test)]
mod tests;
