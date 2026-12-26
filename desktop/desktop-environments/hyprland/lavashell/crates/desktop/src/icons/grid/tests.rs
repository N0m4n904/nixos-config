// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn only_whole_cells_count_and_one_always_fits() {
    let rows_in = |height| rows(Dp::new(height), Dp::new(136.0)).get();
    assert_eq!(rows_in(932.0), 6);
    assert_eq!(rows_in(136.0), 1);
    assert_eq!(rows_in(20.0), 1);
    assert_eq!(rows_in(-40.0), 1);
}
