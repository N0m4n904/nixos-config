// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::Color;

pub const TEXT: Color = Color::WHITE;
pub const SECONDARY: Color = Color::rgba(0xff_ff_ff, 0x90);
pub const MUTED: Color = Color::rgba(0xff_ff_ff, 0x50);
// Less important text on glass that shows the wallpaper sharply.
pub const SECONDARY_ON_PANE: Color = Color::rgba(0xff_ff_ff, 0xa6);
pub const MUTED_ON_PANE: Color = Color::rgba(0xff_ff_ff, 0x6e);
pub const ERROR_ON_PANE: Color = Color::rgb(0xff_b3_ab);
pub const FAINT: Color = Color::rgba(0xff_ff_ff, 0x40);
pub const SCROLL_MARK: Color = Color::rgba(0xff_ff_ff, 0x59);
pub const ACCENT: Color = Color::rgb(0x5e_b6_f7);
pub const BLUE: Color = Color::rgb(0x34_98_db);
pub const AMBER: Color = Color::rgb(0xff_c1_07);
pub const RED: Color = Color::rgb(0xf4_43_36);
pub const GOOD: Color = Color::rgb(0x3d_dc_84);
pub const ERROR: Color = Color::rgb(0xff_8a_80);
pub const ON_LIT: Color = Color::rgb(0x1a_3a_4a);
