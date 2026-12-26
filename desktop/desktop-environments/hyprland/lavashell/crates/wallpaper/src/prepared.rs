// SPDX-License-Identifier: GPL-3.0-only
use crate::{Wallpaper, WallpaperFiles};
use hyprland_ipc::Monitor;
use lavashell::errors::message_chain;
use lavashell::prelude::PixelSize;
use std::collections::HashMap;

pub struct MonitorPixels {
    pub output: String,
    pub pixels: PixelSize,
}

impl From<&Monitor> for MonitorPixels {
    fn from(monitor: &Monitor) -> Self {
        let size = monitor.layout.pixel_size();
        Self {
            output: monitor.name.clone(),
            pixels: PixelSize {
                width: size.width,
                height: size.height,
            },
        }
    }
}

type Prepare<T> = fn(&Wallpaper, PixelSize) -> Option<T>;

pub struct PreparedWallpapers<T> {
    files: WallpaperFiles,
    prepare: Prepare<T>,
    by_output: HashMap<String, SizedPicture<T>>,
}

struct SizedPicture<T> {
    pixels: PixelSize,
    prepared: T,
}

impl<T: Clone> PreparedWallpapers<T> {
    #[must_use]
    pub fn new(files: WallpaperFiles, prepare: Prepare<T>) -> Self {
        Self {
            files,
            prepare,
            by_output: HashMap::new(),
        }
    }

    pub fn forget(&mut self) {
        self.by_output.clear();
    }

    pub fn changed(&mut self, monitors: &[MonitorPixels]) -> Option<HashMap<String, T>> {
        let prepared_for = |monitor: &MonitorPixels| {
            (self.by_output.get(&monitor.output))
                .filter(|prepared| prepared.pixels == monitor.pixels)
        };
        if monitors.len() == self.by_output.len()
            && monitors
                .iter()
                .all(|monitor| prepared_for(monitor).is_some())
        {
            return None;
        }
        let wallpaper = (self.files.read())
            .inspect_err(|failure| log::warn!("{}", message_chain(failure)))
            .ok()?;
        let by_output = (monitors.iter())
            .filter_map(|monitor| {
                let prepared = (prepared_for(monitor).map(|earlier| earlier.prepared.clone()))
                    .or_else(|| (self.prepare)(&wallpaper, monitor.pixels))?;
                let pixels = monitor.pixels;
                Some((monitor.output.clone(), SizedPicture { pixels, prepared }))
            })
            .collect();
        self.by_output = by_output;
        Some(
            (self.by_output.iter())
                .map(|(output, picture)| (output.clone(), picture.prepared.clone()))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests;
