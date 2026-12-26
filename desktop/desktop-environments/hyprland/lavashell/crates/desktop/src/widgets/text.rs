// SPDX-License-Identifier: GPL-3.0-only
use super::Canvas;
use hyprland_glass_text::{Across, GlassLine, GlassStyle};
use lavashell::prelude::*;

pub const PLAIN: Color = Color::WHITE;
const CLEAR: f32 = 0.2;
const CLOUDED: f32 = 0.42;
const MILKY: f32 = 0.55;
// The lit rim of letters this small already covers most of them.
const FROSTED: f32 = 0.5;

pub const TIME: GlassStyle = GlassStyle {
    size: Dp::new(232.0),
    weight: FontWeight::SEMI_BOLD,
    tracking: Em::new(-9.0 / 232.0),
    ink: PLAIN,
    ink_share: CLEAR,
    frost: Dp::ZERO,
};
pub const DATE: GlassStyle = GlassStyle {
    size: Dp::new(30.0),
    weight: FontWeight::SEMI_BOLD,
    tracking: Em::ZERO,
    ink: PLAIN,
    ink_share: MILKY,
    frost: Dp::ZERO,
};
pub const NUMBER: GlassStyle = GlassStyle {
    size: Dp::new(46.0),
    weight: FontWeight::BOLD,
    tracking: Em::new(-1.0 / 46.0),
    ink: PLAIN,
    ink_share: CLOUDED,
    frost: Dp::ZERO,
};
/// Leaves the arrow its room in the column.
pub const NUMBER_BESIDE_ARROW: GlassStyle = GlassStyle {
    size: Dp::new(42.0),
    ..NUMBER
};
pub const UNIT: GlassStyle = GlassStyle {
    size: Dp::new(16.0),
    weight: FontWeight::MEDIUM,
    tracking: Em::ZERO,
    ink: PLAIN,
    ink_share: FROSTED,
    frost: Dp::ZERO,
};
pub const LABEL: GlassStyle = GlassStyle {
    size: Dp::new(13.0),
    weight: FontWeight::NORMAL,
    tracking: Em::ZERO,
    ink: PLAIN,
    ink_share: FROSTED,
    frost: Dp::ZERO,
};

/// Text of one style, some way behind the ink of the text before it on its line.
pub struct Piece {
    pub text: String,
    pub style: GlassStyle,
    pub gap: Dp,
}

impl Piece {
    pub fn new(text: impl Into<String>, style: GlassStyle) -> Self {
        Self {
            text: text.into(),
            style,
            gap: Dp::ZERO,
        }
    }
}

impl Canvas<'_> {
    pub fn write(
        &self,
        ui: &mut Ui,
        key: &str,
        left: Dp,
        above_bottom: Dp,
        pieces: impl IntoIterator<Item = Piece>,
    ) {
        let mut start = left;
        for (place, Piece { text, style, gap }) in pieces.into_iter().enumerate() {
            let line = GlassLine {
                text,
                style,
                across: Across::InkStartsAt(start + gap),
                baseline: self.bottom - above_bottom,
            };
            let Some(end) = self
                .lines
                .compose(ui, (key, place), line, Some(self.wallpaper))
            else {
                return;
            };
            start = end;
        }
    }
}
