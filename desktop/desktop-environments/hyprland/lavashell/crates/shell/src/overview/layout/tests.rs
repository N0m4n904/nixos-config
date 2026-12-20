// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const CELL: Dp = Dp::new(144.0);
const TEN: NonZeroU16 = match NonZeroU16::new(10) {
    Some(ten) => ten,
    None => NonZeroU16::MIN,
};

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
