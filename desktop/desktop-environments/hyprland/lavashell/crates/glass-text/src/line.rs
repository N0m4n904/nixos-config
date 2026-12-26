// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::{Color, Dp, Em, FontWeight};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    pub size: Dp,
    pub weight: FontWeight,
    pub tracking: Em,
    pub ink: Color,
    /// How much ink the glass carries: 0 is clear glass, 1 is solid ink. Small letters need more
    /// of it to stay readable.
    pub ink_share: f32,
    /// How far rough glass blurs what lies behind it: 0 is polished glass.
    pub frost: Dp,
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
