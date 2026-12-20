// SPDX-License-Identifier: GPL-3.0-only
use super::search::{matched_ranges, matching};
use super::{Step, moved, neighbour, selected_index};
use crate::sources::ShownClipboardEntry;
use hyprland_shell_data::clipboard::{
    ClipboardEntry, EntryContent, EntryId, Picture, PictureFormat,
};
use std::num::ParseIntError;
use std::ops::Range;

fn id(number: &str) -> Result<EntryId, ParseIntError> {
    number.parse()
}

fn ids(numbers: &[&str]) -> Result<Vec<EntryId>, ParseIntError> {
    numbers.iter().map(|number| id(number)).collect()
}

fn shown(number: &str, content: EntryContent) -> Result<ShownClipboardEntry, ParseIntError> {
    Ok(ShownClipboardEntry {
        entry: ClipboardEntry {
            id: id(number)?,
            content,
        },
        thumbnail: None,
    })
}

fn history() -> Result<Vec<ShownClipboardEntry>, ParseIntError> {
    let text = |preview: &str| EntryContent::Text(preview.to_owned());
    Ok(vec![
        shown(
            "412",
            text("systemctl --user restart hyprland-shell.service"),
        )?,
        shown(
            "411",
            EntryContent::Picture(Picture {
                format: PictureFormat::Png,
                width: 3440,
                height: 1440,
                approximate_bytes: 2 * 1024 * 1024,
            }),
        )?,
        shown(
            "409",
            text("Hat jemand schon das neue Hyprland ausprobiert?"),
        )?,
        shown(
            "406",
            text("https://wiki.hypr.land/Configuring/Window-Rules/"),
        )?,
        shown("395", text("AC:80:0A:3B:5E:11"))?,
    ])
}

fn matched_ids(history: &[ShownClipboardEntry], query: &str) -> Vec<EntryId> {
    (matching(history, query).iter())
        .map(|found| found.shown.entry.id)
        .collect()
}

#[test]
fn an_empty_search_shows_every_entry_newest_first() -> Result<(), ParseIntError> {
    let history = history()?;
    assert_eq!(
        matched_ids(&history, ""),
        ids(&["412", "411", "409", "406", "395"])?
    );
    Ok(())
}

#[test]
fn searching_keeps_the_text_entries_that_contain_it_in_any_case() -> Result<(), ParseIntError> {
    let history = history()?;
    assert_eq!(matched_ids(&history, "hypr"), ids(&["412", "409", "406"])?);
    assert_eq!(matched_ids(&history, "kubectl"), Vec::<EntryId>::new());
    Ok(())
}

#[test]
fn the_first_match_is_selected_until_another_entry_is_chosen() -> Result<(), ParseIntError> {
    let shown = ids(&["412", "409", "406"])?;
    assert_eq!(selected_index(&shown, None), Some(0));
    assert_eq!(selected_index(&shown, Some(id("406")?)), Some(2));
    assert_eq!(selected_index(&shown, Some(id("411")?)), Some(0));
    assert_eq!(selected_index(&[], Some(id("411")?)), None);
    Ok(())
}

#[test]
fn the_arrow_keys_move_the_selection_and_stop_at_both_ends() {
    assert_eq!(moved(Some(1), 3, Step::Down), Some(2));
    assert_eq!(moved(Some(2), 3, Step::Down), Some(2));
    assert_eq!(moved(Some(1), 3, Step::Up), Some(0));
    assert_eq!(moved(Some(0), 3, Step::Up), Some(0));
    assert_eq!(moved(None, 0, Step::Down), None);
}

#[test]
fn removing_an_entry_selects_the_one_below_or_else_the_one_above() -> Result<(), ParseIntError> {
    let shown = ids(&["412", "409", "406"])?;
    assert_eq!(neighbour(&shown, id("409")?), Some(id("406")?));
    assert_eq!(neighbour(&shown, id("406")?), Some(id("409")?));
    assert_eq!(neighbour(&ids(&["412"])?, id("412")?), None);
    Ok(())
}

#[test]
fn every_match_of_the_search_is_found_in_any_case_by_its_byte_range() {
    let text = "Hyprland crasht, hypr hilft";
    assert_eq!(matched_ranges(text, "HYPR"), [0..4, 17..21]);
    assert_eq!(matched_ranges(text, ""), Vec::<Range<usize>>::new());
    assert_eq!(matched_ranges(text, "kubectl"), Vec::<Range<usize>>::new());
}

#[test]
fn a_match_after_characters_of_several_bytes_spans_whole_characters() {
    let text = "Schließen öffnet ÖFFNEN Fuß";
    assert_eq!(matched_ranges(text, "öff"), [11..15, 19..23]);
    assert_eq!(matched_ranges(text, "ß"), [6..8, 29..31]);
}
