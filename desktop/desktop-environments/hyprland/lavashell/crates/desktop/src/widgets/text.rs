// SPDX-License-Identifier: GPL-3.0-only
use super::Canvas;
use hyprland_glass_text::{Across, GlassLine, GlassStyle, LARGE_LETTERS_INK, SMALL_LETTERS_INK};
use lavashell::prelude::*;

pub const PLAIN: Color = Color::WHITE;

pub const TIME: GlassStyle = GlassStyle {
    size: Dp::new(232.0),
    weight: FontWeight::SEMI_BOLD,
    tracking: Em::new(-9.0 / 232.0),
    ink: PLAIN,
    ink_share: LARGE_LETTERS_INK,
};
pub const DATE: GlassStyle = GlassStyle {
    size: Dp::new(30.0),
    weight: FontWeight::SEMI_BOLD,
    tracking: Em::ZERO,
    ink: PLAIN,
    ink_share: SMALL_LETTERS_INK,
};
pub const NUMBER: GlassStyle = GlassStyle {
    size: Dp::new(46.0),
    weight: FontWeight::BOLD,
    tracking: Em::new(-1.0 / 46.0),
    ink: PLAIN,
    ink_share: LARGE_LETTERS_INK,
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
    ink_share: SMALL_LETTERS_INK,
};
pub const LABEL: GlassStyle = GlassStyle {
    size: Dp::new(13.0),
    weight: FontWeight::NORMAL,
    tracking: Em::ZERO,
    ink: PLAIN,
    ink_share: SMALL_LETTERS_INK,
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
