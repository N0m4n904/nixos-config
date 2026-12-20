// SPDX-License-Identifier: GPL-3.0-only
use crate::sources::ShownClipboardEntry;
use hyprland_shell_data::clipboard::EntryContent;
use std::ops::Range;

pub struct SearchMatch<'a> {
    pub shown: &'a ShownClipboardEntry,
    pub matched: Vec<Range<usize>>,
}

pub fn matching<'a>(history: &'a [ShownClipboardEntry], query: &str) -> Vec<SearchMatch<'a>> {
    (history.iter())
        .filter_map(|shown| {
            let matched = match &shown.entry.content {
                EntryContent::Text(preview) => matched_ranges(preview, query),
                EntryContent::Picture(_) => Vec::new(),
            };
            (query.is_empty() || !matched.is_empty()).then_some(SearchMatch { shown, matched })
        })
        .collect()
}

pub fn matched_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let lowered: Vec<(usize, char)> = (text.char_indices())
        .flat_map(|(at, character)| character.to_lowercase().map(move |lower| (at, lower)))
        .collect();
    let mut ranges = Vec::new();
    let mut from = 0;
    while let Some(first) = next_match(&lowered, &wanted, from) {
        let last = first + wanted.len() - 1;
        ranges.push(lowered[first].0..end_of_character_at(text, lowered[last].0));
        from = last + 1;
    }
    ranges
}

fn next_match(lowered: &[(usize, char)], wanted: &[char], from: usize) -> Option<usize> {
    let rest = lowered.get(from..).filter(|_| !wanted.is_empty())?;
    let found = rest.windows(wanted.len()).position(|window| {
        (window.iter().map(|&(_, character)| character)).eq(wanted.iter().copied())
    })?;
    Some(from + found)
}

fn end_of_character_at(text: &str, at: usize) -> usize {
    (text.get(at..).and_then(|rest| rest.chars().next()))
        .map_or(at, |character| at + character.len_utf8())
}
