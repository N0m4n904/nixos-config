// SPDX-License-Identifier: GPL-3.0-only
use std::path::PathBuf;

pub fn themed_icon(name: &str, size_in_pixels: u16) -> Option<PathBuf> {
    let theme = freedesktop_icons::default_theme_gtk();
    let lookup = freedesktop_icons::lookup(name).with_size(size_in_pixels);
    match theme.as_deref() {
        Some(theme) => lookup.with_theme(theme).find(),
        None => lookup.find(),
    }
}
