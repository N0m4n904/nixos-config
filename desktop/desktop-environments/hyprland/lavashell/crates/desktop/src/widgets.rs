// SPDX-License-Identifier: GPL-3.0-only
//! The clock and the readings of the computer, written on the wallpaper of every monitor.
mod clock;
mod column;
mod meter;
mod sources;
mod text;
mod windows;

use clock::ClockFace;
use column::ColumnContent;
use hyprland_glass_text::{GlassLines, GlassOrder, WrittenGlass};
use hyprland_shell_data::disks::Disk;
use hyprland_shell_data::vitals::Vitals;
use hyprland_widget_cover::{LEFT, WindowAreas, clock_area};
use lavashell::prelude::*;
pub use sources::{WidgetReading, follow};
use std::hash::Hash;
use std::sync::mpsc::Sender;
use std::time::Duration;
pub use windows::WindowReporter;

const COLUMN_WIDTH: Dp = Dp::new(156.0);
const COLUMN_DISTANCE: Dp = Dp::new(196.0);
// Product choice: a widget that waits under a window is this bright, and dims this fast.
const COVERED_OPACITY: f64 = 0.18;
const DIMMING: Duration = Duration::from_millis(280);

#[derive(Clone)]
pub struct Widgets {
    lines: GlassLines,
    clock: State<Option<ClockFace>>,
    vitals: State<Option<Vitals>>,
    fullest_disk: State<Option<Disk>>,
    windows: State<WindowAreas>,
}

/// The wallpaper of one monitor as the widgets write on it, up from its bottom edge.
struct Canvas<'a> {
    lines: &'a GlassLines,
    wallpaper: &'a Image,
    bottom: Dp,
}

impl Widgets {
    pub fn new(orders: Sender<GlassOrder>) -> Self {
        Self {
            lines: GlassLines::new(orders),
            clock: State::new(None),
            vitals: State::new(None),
            fullest_disk: State::new(None),
            windows: State::new(WindowAreas::default()),
        }
    }

    pub fn show(&self, written: WrittenGlass) {
        self.lines.show(written);
    }

    pub fn take(&self, reading: WidgetReading) {
        match reading {
            WidgetReading::Clock(now) => self.clock.set_if_changed(Some(ClockFace::at(&now))),
            WidgetReading::Sample {
                vitals,
                fullest_disk,
            } => {
                self.vitals.set_if_changed(Some(vitals));
                self.fullest_disk.set_if_changed(fullest_disk);
            }
            WidgetReading::Windows(areas) => self.windows.set_if_changed(areas),
        }
    }

    /// Where the widgets begin on a monitor of this height.
    pub fn top(bottom: Dp) -> Dp {
        clock_area(bottom).y
    }

    pub fn compose(&self, ui: &mut Ui, output: &str, wallpaper: &Image) {
        let canvas = Canvas {
            lines: &self.lines,
            wallpaper,
            bottom: ui.viewport().size.height,
        };
        let clock = || self.clock.get();
        self.widget(
            ui,
            output,
            "clock",
            clock_area(canvas.bottom),
            clock,
            |ui, face| {
                clock::compose(ui, &canvas, face);
            },
        );
        let columns =
            || column::contents(self.vitals.get().as_ref(), self.fullest_disk.get().as_ref());
        for place in 0..column::COUNT {
            let left = LEFT + COLUMN_DISTANCE * f64::from(place);
            let area = column::area(left, canvas.bottom);
            let content = || columns().into_iter().nth(place.into());
            self.widget(
                ui,
                output,
                ("column", place),
                area,
                content,
                |ui, content: &ColumnContent| {
                    column::compose(ui, &canvas, left, content);
                },
            );
        }
    }

    /// Draws a widget with its newest content, or with its last one while a window lies over it.
    fn widget<T: Clone + PartialEq + 'static>(
        &self,
        ui: &mut Ui,
        output: &str,
        key: impl Hash,
        area: Rect,
        newest: impl Fn() -> Option<T>,
        compose: impl FnOnce(&mut Ui, &T),
    ) {
        let filling = || Modifier::new().fill_max_width().fill_max_height();
        ui.key(key, filling(), |ui| {
            let covered = self.windows.with(|windows| windows.cover(output, area));
            let shown = ui.state("shown", || None);
            if !covered || shown.peek_with(Option::is_none) {
                shown.set_if_changed(newest());
            }
            let Some(content) = shown.peek() else {
                return;
            };
            let opacity = if covered { COVERED_OPACITY } else { 1.0 };
            let look = match ui.animate("opacity", opacity, Tween::new(DIMMING)) {
                Ok(dimming) => filling().animated_opacity(dimming),
                Err(failure) => {
                    log::warn!("a covered widget cannot dim: {failure}");
                    filling()
                }
            };
            ui.stack(look, |ui| compose(ui, &content));
        });
    }
}
