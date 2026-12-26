// SPDX-License-Identifier: GPL-3.0-only
use super::{MonitorPixels, PreparedWallpapers};
use crate::{Wallpaper, WallpaperFiles};
use image::{ImageResult, RgbImage};
use lavashell::prelude::PixelSize;
use std::path::PathBuf;

fn wallpaper_file(name: &str) -> ImageResult<PathBuf> {
    let file = std::env::temp_dir().join(format!("{name}-{}.png", std::process::id()));
    RgbImage::from_pixel(64, 36, image::Rgb([40, 90, 160])).save(&file)?;
    Ok(file)
}

fn only_default(default: PathBuf) -> WallpaperFiles {
    WallpaperFiles {
        default,
        chosen: PathBuf::from("/nonexistent/chosen"),
    }
}

fn monitor(output: &str, width: u32, height: u32) -> MonitorPixels {
    MonitorPixels {
        output: output.to_owned(),
        pixels: PixelSize { width, height },
    }
}

fn prepared_size(wallpaper: &Wallpaper, pixels: PixelSize) -> Option<PixelSize> {
    wallpaper.backdrop(pixels).map(|_| pixels)
}

#[test]
fn wallpapers_are_prepared_again_only_when_the_monitors_change() -> ImageResult<()> {
    let file = wallpaper_file("prepared-wallpapers")?;
    let mut prepared = PreparedWallpapers::new(only_default(file.clone()), prepared_size);
    let main = monitor("DP-2", 3440, 1440);
    let first = prepared.changed(std::slice::from_ref(&main));
    assert_eq!(
        first.and_then(|by_output| by_output.get("DP-2").copied()),
        Some(main.pixels)
    );
    assert!(prepared.changed(std::slice::from_ref(&main)).is_none());
    let side = monitor("DP-3", 1920, 1080);
    let both = prepared
        .changed(&[main, side])
        .map(|by_output| by_output.len());
    assert_eq!(both, Some(2));
    prepared.forget();
    assert!(prepared.changed(&[monitor("DP-2", 3440, 1440)]).is_some());
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn a_monitor_that_gets_its_size_later_gets_its_wallpaper_then() -> ImageResult<()> {
    let file = wallpaper_file("late-size")?;
    let mut prepared = PreparedWallpapers::new(only_default(file.clone()), Wallpaper::filling);
    let without_size = prepared.changed(&[monitor("HDMI-A-1", 0, 0)]);
    assert_eq!(without_size.map(|by_output| by_output.len()), Some(0));
    let sized = prepared.changed(&[monitor("HDMI-A-1", 64, 36)]);
    assert_eq!(sized.map(|by_output| by_output.len()), Some(1));
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn a_missing_wallpaper_prepares_nothing() {
    let mut prepared = PreparedWallpapers::new(
        only_default(PathBuf::from("/nonexistent/wallpaper.png")),
        prepared_size,
    );
    assert!(prepared.changed(&[monitor("DP-2", 3440, 1440)]).is_none());
}
