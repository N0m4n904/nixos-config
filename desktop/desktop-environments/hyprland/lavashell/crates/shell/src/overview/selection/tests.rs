// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use lavashell::prelude::{Dp, Size};

const ONE: NonZeroUsize = NonZeroUsize::MIN;
const TEN: NonZeroUsize = match NonZeroUsize::new(10) {
    Some(ten) => ten,
    None => ONE,
};

fn shapes(windows: usize, apps: usize) -> Shapes {
    Shapes {
        windows: WindowsShape::Strip { count: windows },
        apps: Grid {
            count: apps,
            columns: TEN,
        },
    }
}

fn spread_shapes(windows: usize, apps: usize) -> Shapes {
    let square = Size::new(Dp::new(900.0), Dp::new(900.0));
    Shapes {
        windows: WindowsShape::SpreadAboveApps(Spread::of(&vec![square; windows], square)),
        ..shapes(0, apps)
    }
}

fn app(index: usize) -> Selection {
    Selection {
        section: Section::Apps,
        index,
    }
}

fn window(index: usize) -> Selection {
    Selection {
        section: Section::Windows,
        index,
    }
}

#[test]
fn a_search_starts_at_the_first_app() {
    assert_eq!(shapes(3, 30).resolve(None), Some(app(0)));
}

#[test]
fn the_spread_starts_at_the_first_window_and_without_windows_nowhere() {
    assert_eq!(spread_shapes(4, 30).resolve(None), Some(window(0)));
    assert_eq!(spread_shapes(0, 30).resolve(None), None);
}

#[test]
fn up_and_down_walk_through_the_spread_rows_and_on_into_the_apps() {
    let shapes = spread_shapes(4, 23);
    assert_eq!(shapes.moved(Some(window(1)), Step::Down), Some(window(3)));
    assert_eq!(shapes.moved(Some(window(3)), Step::Down), Some(app(0)));
    assert_eq!(shapes.moved(Some(app(4)), Step::Up), Some(window(0)));
    assert_eq!(shapes.moved(Some(app(14)), Step::Up), Some(app(4)));
    assert_eq!(shapes.moved(Some(window(0)), Step::Up), Some(window(0)));
}

#[test]
fn a_search_finding_only_windows_selects_the_first_window() {
    assert_eq!(shapes(2, 0).resolve(None), Some(window(0)));
    assert_eq!(shapes(0, 0).resolve(None), None);
}

#[test]
fn a_chosen_item_that_is_gone_falls_back_to_the_first_match() {
    assert_eq!(shapes(3, 7).resolve(Some(app(5))), Some(app(5)));
    assert_eq!(shapes(3, 4).resolve(Some(app(5))), Some(app(0)));
    assert_eq!(spread_shapes(4, 4).resolve(Some(app(5))), Some(window(0)));
}

#[test]
fn the_first_arrow_selects_the_first_app() {
    assert_eq!(shapes(3, 30).moved(None, Step::Down), Some(app(0)));
    assert_eq!(shapes(3, 0).moved(None, Step::Right), Some(window(0)));
}

#[test]
fn left_and_right_follow_the_reading_order_and_stop_at_the_ends() {
    let shapes = shapes(3, 23);
    assert_eq!(shapes.moved(Some(app(10)), Step::Left), Some(app(9)));
    assert_eq!(shapes.moved(Some(app(0)), Step::Left), Some(app(0)));
    assert_eq!(shapes.moved(Some(app(22)), Step::Right), Some(app(22)));
    assert_eq!(shapes.moved(Some(window(1)), Step::Right), Some(window(2)));
}

#[test]
fn up_and_down_move_a_whole_row_within_the_grid() {
    let shapes = shapes(3, 23);
    assert_eq!(shapes.moved(Some(app(4)), Step::Down), Some(app(14)));
    assert_eq!(shapes.moved(Some(app(14)), Step::Up), Some(app(4)));
    assert_eq!(shapes.moved(Some(app(4)), Step::Up), Some(app(4)));
}

#[test]
fn down_onto_a_short_last_row_lands_on_its_last_item() {
    let shapes = shapes(3, 23);
    assert_eq!(shapes.moved(Some(app(15)), Step::Down), Some(app(22)));
    assert_eq!(shapes.moved(Some(app(22)), Step::Down), Some(app(22)));
}

#[test]
fn arrows_stay_within_the_window_row() {
    let shapes = shapes(3, 23);
    assert_eq!(shapes.moved(Some(window(1)), Step::Down), Some(window(1)));
    assert_eq!(shapes.moved(Some(window(1)), Step::Up), Some(window(1)));
}

#[test]
fn tab_jumps_to_the_first_item_of_the_other_section() {
    let shapes = shapes(3, 23);
    assert_eq!(
        shapes.moved(Some(app(12)), Step::OtherSection),
        Some(window(0))
    );
    assert_eq!(
        shapes.moved(Some(window(2)), Step::OtherSection),
        Some(app(0))
    );
}

#[test]
fn tab_stays_when_the_other_section_is_empty() {
    assert_eq!(
        shapes(0, 23).moved(Some(app(12)), Step::OtherSection),
        Some(app(12))
    );
}
