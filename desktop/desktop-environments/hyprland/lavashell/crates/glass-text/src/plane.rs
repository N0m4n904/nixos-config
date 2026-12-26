// SPDX-License-Identifier: GPL-3.0-only
use crate::sampling::between_pixels;
use image::{ImageBuffer, Luma};
use lavashell::prelude::PixelSize;

/// One number for each pixel of a picture.
#[derive(Clone)]
pub struct Plane {
    cells: ImageBuffer<Luma<f32>, Vec<f32>>,
    pub width: u16,
    pub height: u16,
}

impl Plane {
    pub fn from_fn(width: u16, height: u16, cell: impl Fn(u16, u16) -> f32) -> Self {
        let mut cells = ImageBuffer::new(width.into(), height.into());
        for (y, row) in (0..height).zip(cells.rows_mut()) {
            for (x, pixel) in (0..width).zip(row) {
                *pixel = Luma([cell(x, y)]);
            }
        }
        Self {
            cells,
            width,
            height,
        }
    }

    /// The number at a place, or 0 outside the plane.
    pub fn at(&self, x: u16, y: u16) -> f32 {
        (self.cells.get_pixel_checked(x.into(), y.into())).map_or(0.0, |Luma([cell])| *cell)
    }

    pub fn between(&self, at: [f32; 2]) -> f32 {
        let (width, height) = self.cells.dimensions();
        between_pixels(at, PixelSize { width, height }, |x, y| {
            self.cells.get_pixel(x, y).0[0]
        })
    }

    pub fn row(&self, y: u16) -> Vec<f32> {
        (0..self.width).map(|x| self.at(x, y)).collect()
    }

    pub fn column(&self, x: u16) -> Vec<f32> {
        (0..self.height).map(|y| self.at(x, y)).collect()
    }

    pub fn highest(&self) -> f32 {
        self.cells.iter().copied().fold(0.0, f32::max)
    }

    pub fn map(&self, change: impl Fn(f32) -> f32) -> Self {
        Self::from_fn(self.width, self.height, |x, y| change(self.at(x, y)))
    }

    pub fn blurred(&self, sigma: f32) -> Self {
        Self {
            cells: image::imageops::blur(&self.cells, sigma),
            ..*self
        }
    }
}
