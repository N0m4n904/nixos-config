// SPDX-License-Identifier: GPL-3.0-only
//! Text whose letters are glass: they bend the wallpaper behind them and carry a lit rim.
#![forbid(unsafe_code)]
mod distance;
mod frost;
mod letters;
mod lighting;
mod line;
mod lines;
mod plane;
mod relief;
mod sampling;
mod writer;

pub use line::{Across, GlassLine, GlassStyle};
pub use lines::GlassLines;
pub use writer::{GlassOrder, WrittenGlass, write_orders};
