// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const CELL: Dp = Dp::new(144.0);
const TEN: NonZeroU16 = match NonZeroU16::new(10) {
    Some(ten) => ten,
    None => NonZeroU16::MIN,
};

fn room(width: f64) -> RowRoom {
    RowRoom {
        width: Dp::new(width),
        gap: Dp::new(16.0),
        frame: Dp::new(16.0),
        tallest: Dp::new(280.0),
    }
}

#[test]
fn the_grid_takes_as_many_columns_as_fit_up_to_the_most() {
    let columns = |width: f64| column_count(Dp::new(width), CELL, TEN).get();
    assert_eq!(columns(3392.0), 10);
    assert_eq!(columns(1440.0), 10);
    assert_eq!(columns(1439.0), 9);
    assert_eq!(columns(1000.0), 6);
}

#[test]
fn a_grid_narrower_than_one_cell_still_has_one_column() {
    assert_eq!(column_count(Dp::new(80.0), CELL, TEN).get(), 1);
}

#[test]
fn a_few_windows_are_shown_at_the_tallest_height() {
    let aspects = [16.0 / 9.0, 4.0 / 3.0];
    assert_eq!(picture_height(&aspects, room(1440.0)), Dp::new(280.0));
}

#[test]
fn many_windows_shrink_together_to_fill_the_row_exactly() {
    let aspects = [2.0; 4];
    let height = picture_height(&aspects, room(1440.0));
    let fixed = 4.0 * 16.0 + 3.0 * 16.0;
    assert_eq!(height, Dp::new((1440.0 - fixed) / 8.0));
}

#[test]
fn a_row_without_windows_keeps_the_tallest_height() {
    assert_eq!(picture_height(&[], room(1440.0)), Dp::new(280.0));
}

#[test]
fn a_row_too_narrow_for_its_frames_shows_no_picture_height() {
    assert_eq!(picture_height(&[1.0; 10], room(100.0)), Dp::ZERO);
}

#[test]
fn a_window_without_height_counts_as_one_pixel_high() {
    let size = |width, height| WindowSize { width, height };
    assert!((aspect(size(1920, 1080)) - 16.0 / 9.0).abs() < f64::EPSILON);
    assert!((aspect(size(40, 0)) - 40.0).abs() < f64::EPSILON);
}
