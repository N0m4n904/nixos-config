// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::WindowSize;
use lavashell::prelude::Dp;
use std::num::{NonZeroU16, NonZeroUsize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowRoom {
    pub width: Dp,
    pub gap: Dp,
    pub frame: Dp,
    pub tallest: Dp,
}

pub fn column_count(width: Dp, cell: Dp, most: NonZeroU16) -> NonZeroUsize {
    let fitting = (1..=most.get())
        .rev()
        .find(|&count| cell * f64::from(count) <= width);
    NonZeroUsize::from(fitting.and_then(NonZeroU16::new).unwrap_or(NonZeroU16::MIN))
}

pub fn aspect(size: WindowSize) -> f64 {
    f64::from(size.width) / f64::from(size.height.max(1))
}

pub fn picture_height(aspects: &[f64], room: RowRoom) -> Dp {
    let fixed = (aspects.iter()).fold(Dp::ZERO - room.gap, |width, _| {
        width + room.frame + room.gap
    });
    let total_aspect: f64 = aspects.iter().sum();
    if total_aspect <= 0.0 {
        return room.tallest;
    }
    ((room.width - fixed) / total_aspect)
        .min(room.tallest)
        .max(Dp::ZERO)
}

#[cfg(test)]
mod tests;
