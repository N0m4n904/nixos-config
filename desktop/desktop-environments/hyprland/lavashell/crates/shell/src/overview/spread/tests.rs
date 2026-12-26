// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const AREA: Size = Size::new(Dp::new(3200.0), Dp::new(605.0));
const MAXIMIZED: Size = Size::new(Dp::new(3440.0), Dp::new(1400.0));
const FLOATING: Size = Size::new(Dp::new(1250.0), Dp::new(900.0));
const DIALOG: Size = Size::new(Dp::new(300.0), Dp::new(150.0));

fn overlap(one: Rect, other: Rect) -> bool {
    one.x < other.x + other.width
        && other.x < one.x + one.width
        && one.y < other.y + other.height + CAPTION
        && other.y < one.y + one.height + CAPTION
}

#[test]
fn any_number_of_windows_stays_inside_the_area_without_overlapping() {
    for count in 1..40 {
        let windows: Vec<_> = ([MAXIMIZED, FLOATING, DIALOG].into_iter().cycle())
            .take(count)
            .collect();
        let pictures: Vec<_> = Spread::of(&windows, AREA).pictures().collect();
        assert_eq!(pictures.len(), count);
        for (index, picture) in pictures.iter().enumerate() {
            assert!(picture.x >= Dp::ZERO && picture.y >= Dp::ZERO, "{count}");
            assert!(picture.x + picture.width <= AREA.width + ONE, "{count}");
            let bottom = picture.y + picture.height + CAPTION;
            assert!(bottom <= AREA.height + ONE, "{count}");
            for other in &pictures[index + 1..] {
                assert!(!overlap(*picture, *other), "{count}");
            }
        }
    }
}

#[test]
fn a_window_keeps_its_aspect_and_is_never_enlarged() {
    let pictures: Vec<_> = Spread::of(&[MAXIMIZED, DIALOG], AREA).pictures().collect();
    assert_eq!(
        (pictures[1].width, pictures[1].height),
        (DIALOG.width, DIALOG.height)
    );
    let aspect_error = pictures[0].width / pictures[0].height - aspect(MAXIMIZED);
    assert!(aspect_error.abs() < 0.01);
}

#[test]
fn few_windows_share_one_row_and_many_take_more_rows() {
    assert_eq!(Spread::of(&[FLOATING; 3], AREA).rows.len(), 1);
    assert!(Spread::of(&[MAXIMIZED; 12], AREA).rows.len() > 1);
}

#[test]
fn stepping_between_rows_lands_on_the_nearest_window() {
    let square = Size::new(Dp::new(900.0), Dp::new(900.0));
    let spread = Spread::of(&[square; 4], Size::new(Dp::new(900.0), Dp::new(900.0)));
    assert_eq!(spread.rows.len(), 2);
    assert_eq!(spread.beside_row(1, RowStep::Down), Some(3));
    assert_eq!(spread.beside_row(2, RowStep::Up), Some(0));
    assert_eq!(spread.beside_row(3, RowStep::Down), None);
    assert_eq!(spread.beside_row(0, RowStep::Up), None);
}

#[test]
fn no_windows_leave_the_spread_empty() {
    let spread = Spread::of(&[], AREA);
    assert_eq!(spread.count(), 0);
    assert_eq!(spread.beside_row(0, RowStep::Down), None);
}
