// SPDX-License-Identifier: GPL-3.0-only
use super::ListControl;
use crate::format;
use crate::icons;
use crate::panels::page_parts::{caption, sized};
use crate::sources::ShownClipboardEntry;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::clipboard::{EntryContent, EntryId, Picture, PictureFormat};
use lavashell::prelude::*;
use std::ops::Range;

const ROW_HEIGHT: Dp = Dp::new(52.0);
const ROW_ROUNDING: Dp = Dp::new(16.0);
const ROW_LEFT: Dp = Dp::new(12.0);
const ROW_RIGHT: Dp = Dp::new(10.0);
const CONTENT_GAP: Dp = Dp::new(10.0);
const THUMBNAIL_HEIGHT: Dp = Dp::new(40.0);
const THUMBNAIL_NARROWEST: Dp = Dp::new(24.0);
const THUMBNAIL_WIDEST: Dp = Dp::new(120.0);
const THUMBNAIL_ROUNDING: Dp = Dp::new(7.0);
const PLACEHOLDER_ICON: Dp = Dp::new(16.0);
const END_DIAMETER: Dp = Dp::new(24.0);
const END_ICON: Dp = Dp::new(13.0);
const NOT_COPIED: &str = "Not copied. Press Enter to try again.";
const ON_THE_CLIPBOARD: &str = "On the clipboard";
const REMOVE: &str = "Remove from history";
const PICTURE_SEPARATOR: &str = " · ";
const DIMENSION_SEPARATOR: &str = " × ";

pub struct EntryRow<'a> {
    pub shown: &'a ShownClipboardEntry,
    pub matched: &'a [Range<usize>],
    pub selected: bool,
    pub on_clipboard: bool,
    pub copy_failed: bool,
}

pub fn span_of(index: usize, gap: Dp) -> Option<(Dp, Dp)> {
    let top = (ROW_HEIGHT + gap) * f64::from(u32::try_from(index).ok()?);
    Some((top, top + ROW_HEIGHT))
}

pub fn compose(ui: &mut Ui, row: &EntryRow<'_>, list: &ListControl) {
    let id = row.shown.entry.id;
    let material = if row.selected {
        glass::button(ROW_HEIGHT)
    } else {
        glass::card(ROW_HEIGHT)
    };
    let hovering = list.clone();
    let frame = Modifier::new()
        .fill_max_width()
        .height(ROW_HEIGHT)
        .material(material, Corners::all(ROW_ROUNDING))
        .insets(Insets {
            left: ROW_LEFT,
            right: ROW_RIGHT,
            ..Insets::default()
        })
        .gap(CONTENT_GAP)
        .align_items(Align::Center)
        .on_hover(move |hover| {
            if hover.phase != HoverPhase::Left {
                hovering.choose(id);
            }
        });
    ui.key(id, Modifier::new().fill_max_width(), |ui| {
        ui.row(frame, |ui| {
            let copying = list.clone();
            let button = Modifier::new()
                .weight(1.0)
                .fill_max_height()
                .accessible_name(accessible_name(&row.shown.entry.content));
            ui.button(
                button,
                move || copying.copy(id),
                |ui| {
                    let line = Modifier::new()
                        .fill_max_width()
                        .fill_max_height()
                        .gap(CONTENT_GAP)
                        .align_items(Align::Center);
                    ui.row(line, |ui| compose_content(ui, row));
                },
            );
            compose_end(ui, row, id, list);
        });
    });
}

fn compose_content(ui: &mut Ui, row: &EntryRow<'_>) {
    match &row.shown.entry.content {
        EntryContent::Text(preview) => {
            let lines = if row.copy_failed { 1 } else { 2 };
            ui.column(Modifier::new().weight(1.0), |ui| {
                let text = highlighted(row.matched)
                    .max_lines(lines)
                    .font_size(type_size::BODY)
                    .color(tint::TEXT);
                ui.text(preview.clone(), text);
                compose_copy_failure(ui, row.copy_failed);
            });
        }
        EntryContent::Picture(picture) => {
            compose_thumbnail(ui, picture, row.shown.thumbnail.clone());
            ui.column(Modifier::new().weight(1.0), |ui| {
                let label = Modifier::new()
                    .max_lines(1)
                    .font_size(type_size::BODY)
                    .color(tint::TEXT);
                ui.text(picture_label(picture), label);
                if row.copy_failed {
                    compose_copy_failure(ui, true);
                } else {
                    let size = format::binary_size(picture.approximate_bytes);
                    ui.text(size, caption(tint::SECONDARY).max_lines(1));
                }
            });
        }
    }
}

fn highlighted(matched: &[Range<usize>]) -> Modifier {
    let colored = (matched.iter())
        .map(|range| ColoredRange {
            range: range.clone(),
            color: tint::ACCENT,
        })
        .collect();
    let bold = (matched.iter())
        .map(|range| TextSpan::weighted(range.clone(), FontWeight::BOLD))
        .collect();
    Modifier::new().colored_ranges(colored).text_spans(bold)
}

fn compose_copy_failure(ui: &mut Ui, failed: bool) {
    if failed {
        ui.text(NOT_COPIED, caption(tint::ERROR).max_lines(1));
    }
}

fn compose_thumbnail(ui: &mut Ui, picture: &Picture, thumbnail: Option<Image>) {
    let aspect = f64::from(picture.width) / f64::from(picture.height.max(1));
    let width = (THUMBNAIL_HEIGHT * aspect)
        .max(THUMBNAIL_NARROWEST)
        .min(THUMBNAIL_WIDEST);
    let rounded = Modifier::new().clip(Corners::all(THUMBNAIL_ROUNDING));
    let Some(thumbnail) = thumbnail else {
        compose_thumbnail_placeholder(ui, width, rounded);
        return;
    };
    let fit = ImageFit::Cover(ImagePlacement::default());
    ui.image(thumbnail, Size::new(width, THUMBNAIL_HEIGHT), fit, rounded);
}

fn compose_thumbnail_placeholder(ui: &mut Ui, width: Dp, rounded: Modifier) {
    let frame = rounded
        .width(width)
        .height(THUMBNAIL_HEIGHT)
        .material(
            glass::card(THUMBNAIL_HEIGHT),
            Corners::all(THUMBNAIL_ROUNDING),
        )
        .align_items(Align::Center);
    ui.row(frame, |ui| {
        ui.space(Modifier::new());
        let icon = Modifier::new().color(tint::SECONDARY);
        ui.icon(icons::picture(), sized(PLACEHOLDER_ICON), icon);
        ui.space(Modifier::new());
    });
}

fn compose_end(ui: &mut Ui, row: &EntryRow<'_>, id: EntryId, list: &ListControl) {
    if row.on_clipboard {
        let check = Modifier::new()
            .padding((END_DIAMETER - END_ICON) / 2.0)
            .accessible_name(ON_THE_CLIPBOARD)
            .color(tint::ACCENT);
        ui.icon(icons::checked(), sized(END_ICON), check);
    } else if row.selected {
        let removing = list.clone();
        let circle = Modifier::new()
            .material(
                glass::button(END_DIAMETER),
                Corners::all(END_DIAMETER / 2.0),
            )
            .padding((END_DIAMETER - END_ICON) / 2.0)
            .accessible_name(REMOVE)
            .color(tint::TEXT);
        ui.icon_button(icons::close(), sized(END_ICON), circle, move || {
            removing.remove(id);
        });
    }
}

fn accessible_name(content: &EntryContent) -> String {
    match content {
        EntryContent::Text(preview) => preview.clone(),
        EntryContent::Picture(picture) => picture_label(picture),
    }
}

fn picture_label(picture: &Picture) -> String {
    format!(
        "{}{PICTURE_SEPARATOR}{}{DIMENSION_SEPARATOR}{}",
        format_name(picture.format),
        picture.width,
        picture.height
    )
}

fn format_name(format: PictureFormat) -> &'static str {
    match format {
        PictureFormat::Png => "PNG",
        PictureFormat::Jpeg => "JPEG",
        PictureFormat::Gif => "GIF",
        PictureFormat::Bmp => "BMP",
        PictureFormat::Tiff => "TIFF",
    }
}
