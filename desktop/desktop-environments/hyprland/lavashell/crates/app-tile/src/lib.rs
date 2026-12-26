// SPDX-License-Identifier: GPL-3.0-only
//! An app as the overview and the desktop show it: its icon above its name.
#![forbid(unsafe_code)]
mod item_look;

use hyprland_glass::{tint, type_size};
pub use item_look::item_look;
use lavashell::prelude::*;

pub const CELL: Size = Size::new(Dp::new(144.0), Dp::new(136.0));
/// The room a grid leaves around the tile in each cell.
pub const INSET: Dp = Dp::new(6.0);
// Icons are drawn 64 logical pixels wide; this many pixels stay sharp up to scale 2.
pub const ICON_PIXELS: u16 = 128;
const TILE: Size = Size::new(
    Dp::new(CELL.width.get() - 2.0 * INSET.get()),
    Dp::new(CELL.height.get() - 2.0 * INSET.get()),
);
const ROUNDING: Dp = Dp::new(22.0);
const TOP_PADDING: Dp = Dp::new(12.0);
const SIDE_PADDING: Dp = Dp::new(8.0);
const ICON: Dp = Dp::new(64.0);
const LABEL_GAP: Dp = Dp::new(8.0);
const LABEL_LINES: usize = 2;
const SHADE: Color = Color::rgb(0x00_00_00);
// One coat looks too faint on a bright picture, since colors are mixed in linear light.
const NAME_SHADE_COATS: usize = 2;
const NAME_SHADES: [Shade; 2] = [
    Shade {
        drop: Dp::ZERO,
        blur: Dp::new(3.0),
    },
    Shade {
        drop: Dp::new(1.0),
        blur: Dp::new(1.0),
    },
];
const ICON_SHADE: Shade = Shade {
    drop: Dp::new(2.0),
    blur: Dp::new(3.0),
};
const ICON_SHADE_OPACITY: f64 = 0.65;

struct Shade {
    drop: Dp,
    blur: Dp,
}

impl Shade {
    fn look(&self) -> Modifier {
        Modifier::new().offset(Dp::ZERO, self.drop).blur(self.blur)
    }
}

/// What a tile lies on.
#[derive(Clone, Copy)]
pub enum Ground<'a> {
    Dark,
    /// As bright as the picture happens to be, so the icon and its name get a dark shade.
    Wallpaper {
        icon_silhouette: Option<&'a Image>,
    },
}

pub struct AppTile<'a> {
    pub name: &'a str,
    pub icon: Option<&'a Image>,
    pub selected: bool,
    pub ground: Ground<'a>,
}

pub fn compose(ui: &mut Ui, app: &AppTile<'_>, press: impl FnMut(Activation) + 'static) {
    let tile = item_look(TILE.height, ROUNDING, app.selected, app.ground)
        .size(TILE.width, TILE.height)
        .insets(Insets {
            top: TOP_PADDING,
            left: SIDE_PADDING,
            right: SIDE_PADDING,
            ..Insets::default()
        })
        .gap(LABEL_GAP)
        .align_items(Align::Center)
        .accessible_name(app.name)
        .on_activate(press);
    ui.column(tile, |ui| {
        ui.stack(Modifier::new().size(ICON, ICON), |ui| {
            if let Ground::Wallpaper {
                icon_silhouette: Some(silhouette),
            } = app.ground
            {
                let shade = ICON_SHADE.look().opacity(ICON_SHADE_OPACITY);
                draw_icon(ui, silhouette, shade);
            }
            if let Some(icon) = app.icon {
                draw_icon(ui, icon, Modifier::new());
            }
        });
        match app.ground {
            Ground::Dark => write_name(ui, app.name, tint::TEXT, Modifier::new()),
            Ground::Wallpaper { .. } => ui.stack(Modifier::new().fill_max_width(), |ui| {
                for shade in NAME_SHADES
                    .iter()
                    .cycle()
                    .take(NAME_SHADES.len() * NAME_SHADE_COATS)
                {
                    write_name(ui, app.name, SHADE, shade.look());
                }
                write_name(ui, app.name, tint::TEXT, Modifier::new());
            }),
        }
    });
}

fn draw_icon(ui: &mut Ui, icon: &Image, look: Modifier) {
    ui.image(
        icon.clone(),
        Size::new(ICON, ICON),
        ImageFit::Contain(ImagePlacement::default()),
        look,
    );
}

fn write_name(ui: &mut Ui, name: &str, color: Color, look: Modifier) {
    let centered = TextStyle {
        alignment: TextAlignment::Center,
        ..ui.local(&TEXT_STYLE)
    };
    let label = look
        .text_style(centered)
        .fill_max_width()
        .max_lines(LABEL_LINES)
        .font_size(type_size::BODY)
        .font_weight(FontWeight::MEDIUM)
        .color(color);
    ui.text(name, label);
}
