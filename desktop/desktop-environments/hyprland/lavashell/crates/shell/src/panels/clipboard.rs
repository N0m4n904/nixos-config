// SPDX-License-Identifier: GPL-3.0-only
mod entry_row;
mod search;
#[cfg(test)]
mod tests;

use super::page_parts::{self as parts, Pill, PillLook};
use crate::actions::Actions;
use crate::icons;
use crate::readings::Readings;
use entry_row::EntryRow;
use hyprland_glass::{self as glass, tint};
use hyprland_shell_data::clipboard::{ClipboardCommand, CopyOutcome, EntryId};
use lavashell::prelude::*;
use search::matching;

const TITLE: &str = "Clipboard history";
const SEARCH: &str = "Search";
const SEARCH_FIELD: &str = "clipboard-search";
const NO_HISTORY: &str = "No clipboard history";
const NO_MATCHES: &str = "No matches";
const UNREADABLE: &str = "Clipboard history cannot be read";
const TRY_AGAIN: &str = "Try again";
const LIST_HEIGHT: Dp = Dp::new(450.0);
const ROW_GAP: Dp = Dp::new(6.0);
const SEARCH_GAP: Dp = Dp::new(8.0);
const SEARCH_ICON: Dp = Dp::new(14.0);
const FADE_HEIGHT: Dp = Dp::new(26.0);
const MARK_WIDTH: Dp = Dp::new(3.0);
const MARK_INSET: Dp = Dp::new(1.0);
const MARK_ROUNDING: Dp = Dp::new(2.0);
const MARK_CLEARANCE: Dp = Dp::new(8.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Up,
    Down,
}

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    parts::compose_title(ui, TITLE);
    once_per_opening(ui, actions);
    let Some(history) = readings.clipboard.get() else {
        compose_unreadable(ui, actions);
        return;
    };
    let query = ui.state("query", String::new);
    let chosen = ui.state("chosen", || None::<EntryId>);
    let asked = ui.state("asked-to-copy", || None::<EntryId>);
    let scroll = ui
        .state("scroll", || ScrollState::new(Axis::Vertical))
        .peek();
    let shown = matching(&history, &query.get());
    let ids: Vec<EntryId> = shown.iter().map(|found| found.shown.entry.id).collect();
    let selected = selected_index(&ids, chosen.get());
    let list = ListControl {
        ids,
        selected,
        chosen,
        asked,
        scroll,
        actions: actions.clone(),
    };
    compose_search(ui, &query, &list);
    if history.is_empty() {
        parts::compose_note(ui, NO_HISTORY);
        return;
    }
    if shown.is_empty() {
        parts::compose_note(ui, NO_MATCHES);
        return;
    }
    let on_clipboard = history.first().map(|newest| newest.entry.id);
    let failed = match readings.clipboard_copy.get() {
        Some(CopyOutcome::Failed(entry)) => list.asked.get().filter(|asked| *asked == entry),
        Some(CopyOutcome::Copied(_)) | None => None,
    };
    let overflowing = (list.scroll)
        .select(|view| view.content.height > view.viewport.height)
        .get();
    let frame = Modifier::new()
        .fill_max_width()
        .max_height(LIST_HEIGHT)
        .gap(ROW_GAP)
        .insets(right_inset(if overflowing {
            MARK_CLEARANCE
        } else {
            Dp::ZERO
        }));
    ui.stack(Modifier::new().fill_max_width(), |ui| {
        ui.scroll(list.scroll.clone(), frame, |ui| {
            for (index, found) in shown.iter().enumerate() {
                let id = found.shown.entry.id;
                let row = EntryRow {
                    shown: found.shown,
                    matched: &found.matched,
                    selected: list.selected == Some(index),
                    on_clipboard: on_clipboard == Some(id),
                    copy_failed: failed == Some(id),
                };
                entry_row::compose(ui, &row, &list);
            }
        });
        compose_bottom_fade(ui, &list.scroll);
        compose_scroll_mark(ui, &list.scroll, overflowing);
    });
}

fn right_inset(right: Dp) -> Insets {
    Insets {
        right,
        ..Insets::default()
    }
}

fn compose_scroll_mark(ui: &mut Ui, scroll: &ScrollState, overflowing: bool) {
    let track = scroll.viewport().height;
    let edge = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .insets(right_inset(MARK_INSET))
        .shown_when(overflowing);
    ui.row(edge, |ui| {
        ui.space(Modifier::new());
        let rail = Modifier::new().width(MARK_WIDTH).height(track);
        ui.scrollbar(scroll.clone(), rail, |ui, bar| {
            let mark = (bar.follow(track))
                .background(tint::SCROLL_MARK)
                .clip(Corners::all(MARK_ROUNDING));
            ui.spacer(MARK_WIDTH, bar.thumb_length(track), mark);
        });
    });
}

fn compose_bottom_fade(ui: &mut Ui, scroll: &ScrollState) {
    let more_below = scroll.select(|view| view.offset + view.viewport.height < view.content.height);
    let edge = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .shown_when(more_below.get());
    ui.column(edge, |ui| {
        ui.space(Modifier::new());
        let fade = Modifier::new()
            .fill_max_width()
            .height(FADE_HEIGHT)
            .background(glass::bottom_fade(FADE_HEIGHT));
        ui.column(fade, |_| {});
    });
}

fn once_per_opening(ui: &mut Ui, actions: &Actions) {
    let (focus, reloading) = (ui.focus_requests(), actions.clone());
    drop(ui.state("opened", move || {
        focus.focus(SEARCH_FIELD);
        reloading.clipboard(ClipboardCommand::Reload);
    }));
}

fn compose_unreadable(ui: &mut Ui, actions: &Actions) {
    parts::compose_centered(ui, UNREADABLE, parts::caption(tint::ERROR));
    let pill = Pill {
        label: TRY_AGAIN,
        look: PillLook::Plain(tint::TEXT),
        enabled: true,
    };
    let reloading = actions.clone();
    parts::compose_pill_button(ui, &pill, move || {
        reloading.clipboard(ClipboardCommand::Reload);
    });
}

fn compose_search(ui: &mut Ui, query: &State<String>, list: &ListControl) {
    let well = parts::field_well()
        .gap(SEARCH_GAP)
        .align_items(Align::Center);
    ui.row(well, |ui| {
        let icon = Modifier::new().color(tint::SECONDARY);
        ui.icon(icons::search(), parts::sized(SEARCH_ICON), icon);
        let keys = list.clone();
        let field = parts::field_text(Modifier::new().weight(1.0))
            .accessible_name(SEARCH)
            .on_key(move |key| keys.press(key))
            .tag(SEARCH_FIELD);
        let options = TextFieldOptions {
            placeholder: SEARCH.to_owned(),
            hints: TextHints::default(),
        };
        let (typed, chosen) = (query.clone(), list.chosen.clone());
        ui.text_input(query.get(), options, field, move |text| {
            typed.set(text);
            chosen.set(None);
        });
    });
}

#[derive(Clone)]
struct ListControl {
    ids: Vec<EntryId>,
    selected: Option<usize>,
    chosen: State<Option<EntryId>>,
    asked: State<Option<EntryId>>,
    scroll: ScrollState,
    actions: Actions,
}

impl ListControl {
    fn press(&self, key: Shortcut) -> bool {
        let unmodified = key == Shortcut::key(key.key);
        match key.key {
            Key::Enter if unmodified => self.act_on_selected(Self::copy),
            Key::Delete if unmodified => self.act_on_selected(Self::remove),
            Key::Up if unmodified => self.step(Step::Up),
            Key::Down if unmodified => self.step(Step::Down),
            _ => return false,
        }
        true
    }

    fn act_on_selected(&self, act: fn(&Self, EntryId)) {
        if let Some(&entry) = self.selected.and_then(|index| self.ids.get(index)) {
            act(self, entry);
        }
    }

    fn step(&self, step: Step) {
        let Some(index) = moved(self.selected, self.ids.len(), step) else {
            return;
        };
        self.chosen.set(self.ids.get(index).copied());
        if let Some((top, bottom)) = entry_row::span_of(index, ROW_GAP) {
            self.scroll.reveal(top, bottom);
        }
    }

    fn choose(&self, entry: EntryId) {
        self.chosen.set_if_changed(Some(entry));
    }

    fn copy(&self, entry: EntryId) {
        self.asked.set(Some(entry));
        self.actions.clipboard(ClipboardCommand::Copy(entry));
    }

    fn remove(&self, entry: EntryId) {
        self.chosen.set(neighbour(&self.ids, entry));
        self.actions.clipboard(ClipboardCommand::Remove(entry));
    }
}

fn selected_index(ids: &[EntryId], chosen: Option<EntryId>) -> Option<usize> {
    (chosen.and_then(|chosen| ids.iter().position(|id| *id == chosen)))
        .or_else(|| (!ids.is_empty()).then_some(0))
}

fn moved(selected: Option<usize>, count: usize, step: Step) -> Option<usize> {
    let selected = selected?;
    match step {
        Step::Up => Some(selected.saturating_sub(1)),
        Step::Down => Some((selected + 1).min(count.checked_sub(1)?)),
    }
}

fn neighbour(ids: &[EntryId], removed: EntryId) -> Option<EntryId> {
    let index = ids.iter().position(|id| *id == removed)?;
    (ids.get(index + 1))
        .or_else(|| index.checked_sub(1).and_then(|earlier| ids.get(earlier)))
        .copied()
}
