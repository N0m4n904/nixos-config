// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::{Dp, Rect, Size};
use std::iter;

pub const CAPTION: Dp = Dp::new(36.0);
const GAP: Dp = Dp::new(56.0);
const ONE: Dp = Dp::new(1.0);

#[derive(Clone, Debug, PartialEq)]
pub struct Spread {
    rows: Vec<Vec<Rect>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStep {
    Up,
    Down,
}

impl Spread {
    pub fn of(windows: &[Size], area: Size) -> Self {
        let rows = (1..=windows.len())
            .map(|count| split_into_rows(windows, count))
            .max_by(|one, other| row_height(one, area).total_cmp(&row_height(other, area)))
            .unwrap_or_default();
        Self {
            rows: place_rows(&rows, area),
        }
    }

    pub fn pictures(&self) -> impl Iterator<Item = Rect> {
        self.rows.iter().flatten().copied()
    }

    pub fn count(&self) -> usize {
        self.rows.iter().map(Vec::len).sum()
    }

    pub fn beside_row(&self, index: usize, step: RowStep) -> Option<usize> {
        let (row, column) = self.place_of(index)?;
        let target = match step {
            RowStep::Up => row.checked_sub(1)?,
            RowStep::Down => row + 1,
        };
        let from = centre(self.rows[row][column]);
        let nearest = (self.rows.get(target)?.iter().enumerate()).min_by(|(_, one), (_, other)| {
            let distance = |picture: Rect| (centre(picture) - from).abs();
            distance(**one).total_cmp(&distance(**other))
        });
        let before: usize = self.rows[..target].iter().map(Vec::len).sum();
        nearest.map(|(column, _)| before + column)
    }

    fn place_of(&self, index: usize) -> Option<(usize, usize)> {
        let places = self.rows.iter().enumerate();
        places
            .flat_map(|(row, pictures)| iter::repeat(row).zip(0..pictures.len()))
            .nth(index)
    }
}

fn split_into_rows(windows: &[Size], count: usize) -> Vec<Vec<Size>> {
    let whole: f64 = windows.iter().copied().map(aspect).sum();
    let mut rows = vec![Vec::new(); count];
    let mut passed = 0.0;
    for window in windows.iter().copied() {
        let middle = passed + aspect(window) / 2.0;
        passed += aspect(window);
        let filled = (1..count)
            .take_while(|&row| middle * as_factor(count) >= whole * as_factor(row))
            .count();
        rows[filled].push(window);
    }
    rows.retain(|row| !row.is_empty());
    rows
}

fn row_height(rows: &[Vec<Size>], area: Size) -> Dp {
    let count = as_factor(rows.len());
    let highest = (area.height - CAPTION * count - gaps_between(rows.len())) / count;
    (rows.iter())
        .map(|row| {
            let aspects: f64 = row.iter().copied().map(aspect).sum();
            (area.width - gaps_between(row.len())) / aspects
        })
        .fold(highest, Dp::min)
        .max(ONE)
}

fn place_rows(rows: &[Vec<Size>], area: Size) -> Vec<Vec<Rect>> {
    let height = row_height(rows, area);
    let taken = (height + CAPTION) * as_factor(rows.len()) + gaps_between(rows.len());
    let mut top = (area.height - taken) / 2.0;
    (rows.iter())
        .map(|row| {
            let placed = place_row(row, top, height, area.width);
            top += height + CAPTION + GAP;
            placed
        })
        .collect()
}

fn place_row(row: &[Size], top: Dp, height: Dp, width: Dp) -> Vec<Rect> {
    let sizes: Vec<_> = row.iter().map(|window| shrunk(*window, height)).collect();
    let taken = sizes.iter().map(|size| size.width).sum::<Dp>() + gaps_between(row.len());
    let mut left = (width - taken) / 2.0;
    (sizes.into_iter())
        .map(|size| {
            let above = (height - size.height) / 2.0;
            let picture = Rect::new(
                left.round(),
                (top + above).round(),
                size.width.round().max(ONE),
                size.height.round().max(ONE),
            );
            left += size.width + GAP;
            picture
        })
        .collect()
}

fn shrunk(window: Size, height: Dp) -> Size {
    let height = height.min(window.height.max(ONE));
    Size::new(height * aspect(window), height)
}

fn aspect(window: Size) -> f64 {
    window.width.max(ONE) / window.height.max(ONE)
}

fn centre(picture: Rect) -> Dp {
    picture.x + picture.width / 2.0
}

fn gaps_between(count: usize) -> Dp {
    GAP * as_factor(count.saturating_sub(1))
}

fn as_factor(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests;
