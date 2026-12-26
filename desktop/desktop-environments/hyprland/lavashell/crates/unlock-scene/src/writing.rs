// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass_text::{Across, GlassLine, GlassLines, GlassStyle};
use lavashell::prelude::*;

/// The wallpaper behind this text can be busy, so its glass is rough.
pub const FROST: Dp = Dp::new(16.0);

/// Glass text centred in the column, over the wallpaper it bends.
pub struct Writing<'a> {
    pub lines: &'a GlassLines,
    pub wallpaper: Option<&'a Image>,
    pub column_top: Dp,
}

impl Writing<'_> {
    pub fn write(
        &self,
        ui: &mut Ui,
        key: &str,
        text: String,
        style: GlassStyle,
        below_column_top: Dp,
    ) {
        let line = GlassLine {
            text,
            style,
            across: Across::InkCenteredAt(ui.viewport().size.width / 2.0),
            baseline: self.column_top + below_column_top,
        };
        if self.lines.compose(ui, key, line, self.wallpaper).is_none() {
            log::debug!("the {key} is still being written");
        }
    }
}
