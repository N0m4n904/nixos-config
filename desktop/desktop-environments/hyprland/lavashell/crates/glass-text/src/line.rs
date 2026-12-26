// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::{Color, Dp, Em, FontWeight};

/// The ink large letters need to stay readable over a busy wallpaper.
pub const LARGE_LETTERS_INK: f32 = 0.5;
/// The ink small letters need, whose lit rim already covers much of them.
pub const SMALL_LETTERS_INK: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    pub size: Dp,
    pub weight: FontWeight,
    pub tracking: Em,
    pub ink: Color,
    /// How much ink the glass carries: 0 is clear glass, 1 is solid ink. Small letters need more
    /// of it to stay readable.
    pub ink_share: f32,
}

/// Where a line stands from left to right on its surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Across {
    InkStartsAt(Dp),
    InkCenteredAt(Dp),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlassLine {
    pub text: String,
    pub style: GlassStyle,
    pub across: Across,
    pub baseline: Dp,
}
