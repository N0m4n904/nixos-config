// SPDX-License-Identifier: GPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const BYTES_PER_PIXEL: usize = 4;
const PNG: &str = "png";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayIcon {
    name: Option<String>,
    theme_path: Option<PathBuf>,
    pixmaps: Vec<Pixmap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixmap {
    pub width: u32,
    pub height: u32,
    argb: Arc<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconImage {
    PngFile(PathBuf),
    Pixels(Pixmap),
}

impl TrayIcon {
    pub(super) fn new(
        name: Option<String>,
        theme_path: Option<PathBuf>,
        pixmaps: Vec<Pixmap>,
    ) -> Option<Self> {
        (name.is_some() || !pixmaps.is_empty()).then_some(Self {
            name,
            theme_path,
            pixmaps,
        })
    }

    #[must_use]
    pub fn image(&self, size_in_pixels: u16) -> Option<IconImage> {
        let named = self.name.as_deref().and_then(|name| {
            (self.theme_path.as_deref())
                .and_then(|theme_path| png_under(theme_path, name))
                .or_else(|| themed_png(name, size_in_pixels))
        });
        named.map(IconImage::PngFile).or_else(|| {
            self.pixmap_for(size_in_pixels)
                .cloned()
                .map(IconImage::Pixels)
        })
    }

    fn pixmap_for(&self, size_in_pixels: u16) -> Option<&Pixmap> {
        let wanted = u32::from(size_in_pixels);
        let large_enough = (self.pixmaps.iter())
            .filter(|pixmap| pixmap.width >= wanted)
            .min_by_key(|pixmap| pixmap.width);
        large_enough.or_else(|| self.pixmaps.iter().max_by_key(|pixmap| pixmap.width))
    }
}

impl Pixmap {
    pub(super) fn new(width: i32, height: i32, argb: Vec<u8>) -> Option<Self> {
        let width = u32::try_from(width).ok().filter(|width| *width > 0)?;
        let height = u32::try_from(height).ok().filter(|height| *height > 0)?;
        let pixels = usize::try_from(u64::from(width) * u64::from(height)).ok()?;
        (argb.len() == pixels.checked_mul(BYTES_PER_PIXEL)?).then(|| Self {
            width,
            height,
            argb: argb.into(),
        })
    }

    // StatusNotifierItem pixmaps are ARGB32 in network byte order.
    // https://www.freedesktop.org/wiki/Specifications/StatusNotifierItem/Icons/ (checked 2026-12-17)
    #[must_use]
    pub fn straight_rgba(&self) -> Vec<[u8; 4]> {
        (self.argb.as_chunks::<BYTES_PER_PIXEL>().0.iter())
            .map(|&[alpha, red, green, blue]| [red, green, blue, alpha])
            .collect()
    }
}

fn themed_png(name: &str, size_in_pixels: u16) -> Option<PathBuf> {
    let theme = freedesktop_icons::default_theme_gtk();
    let lookup = freedesktop_icons::lookup(name).with_size(size_in_pixels);
    let found = match theme.as_deref() {
        Some(theme) => lookup.with_theme(theme).find(),
        None => lookup.find(),
    };
    found.filter(|path| is_png(path))
}

fn png_under(directory: &Path, name: &str) -> Option<PathBuf> {
    let file = directory.join(format!("{name}.{PNG}"));
    if file.is_file() {
        return Some(file);
    }
    let mut children: Vec<PathBuf> = (fs::read_dir(directory).ok()?)
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    children.sort();
    children.iter().find_map(|child| png_under(child, name))
}

fn is_png(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == PNG)
}
