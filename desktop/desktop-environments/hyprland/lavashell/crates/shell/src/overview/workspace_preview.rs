// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::shown::{PREVIEW_PERCENT, ShownWindow};
use super::window_picture;
use crate::window_commands::WindowCommand;
use hyprland_glass::tint;
use hyprland_ipc::WindowAddress;
use lavashell::prelude::*;

const ROUNDING: Dp = Dp::new(14.0);
const EDGE: Color = Color::rgba(0xff_ff_ff, 0x29);
const EDGE_WIDTH: Dp = Dp::new(1.0);
const EMPTY: Color = Color::rgba(0x00_00_00, 0x4d);
const RING: Dp = Dp::new(2.0);
const RING_GAP: Dp = Dp::new(2.0);

pub struct WorkspacePreview<'a> {
    pub stacked: &'a [ShownWindow],
    pub selected: Option<WindowAddress>,
    pub output: Option<&'a str>,
    pub monitor: Size,
    pub wallpaper: Option<&'a Image>,
}

pub fn compose(ui: &mut Ui, preview: &WorkspacePreview<'_>, opener: &Opener) {
    let size = Size::new(
        shrunk(preview.monitor.width),
        shrunk(preview.monitor.height),
    );
    let corners = Corners::all(ROUNDING);
    let frame = Modifier::new()
        .size(size.width, size.height)
        .background(EMPTY)
        .border(EDGE, EDGE_WIDTH, corners)
        .clip(corners);
    ui.stack(frame, |ui| {
        if let Some(wallpaper) = preview.wallpaper {
            ui.image(wallpaper.clone(), size, ImageFit::cover(), Modifier::new());
        }
        for window in preview.stacked.iter().rev() {
            if let Some(area) = window.area_on(preview.output) {
                let selected = preview.selected == Some(window.address);
                ui.key(window.address, Modifier::new(), |ui| {
                    compose_window(ui, window, area, selected, opener);
                });
            }
        }
    });
}

fn compose_window(ui: &mut Ui, window: &ShownWindow, area: Rect, selected: bool, opener: &Opener) {
    let (opening, command) = (opener.clone(), WindowCommand::BringToFront(window.address));
    let corners = Corners::all(window_picture::ROUNDING);
    let placed = Modifier::new()
        .offset(shrunk(area.x), shrunk(area.y))
        .accessible_name(window.title.clone())
        .on_activate(move |_| opening.open(command.clone()));
    let ringed = if selected {
        placed.outline(tint::ACCENT, RING, corners, RING_GAP)
    } else {
        placed
    };
    ui.column(ringed, |ui| {
        let picture = Size::new(shrunk(area.width), shrunk(area.height));
        window_picture::compose(ui, window, picture);
    });
}

fn shrunk(length: Dp) -> Dp {
    length * f64::from(PREVIEW_PERCENT) / 100.0
}
