// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const BAR: Dp = Dp::new(3432.0);
const SOURCE: Dp = Dp::new(610.0);

fn right_end(rect: Rect) -> Dp {
    rect.x + rect.width
}

#[test]
fn a_closed_bar_shows_only_its_right_part() {
    let Stream { head, neck, source } = Stream::at(0.0, 0.0, BAR, SOURCE);
    assert_eq!(
        source,
        Rect::new(BAR - SOURCE, Dp::ZERO, SOURCE, BAR_HEIGHT)
    );
    for part in [head, neck] {
        assert!(part.x >= source.x + DEPTH && right_end(part) <= right_end(source) - DEPTH);
        assert_eq!(part.height, BAR_HEIGHT);
    }
}

#[test]
fn an_open_bar_covers_its_whole_width_at_full_height() {
    let Stream { head, neck, source } = Stream::at(1.0, 1.0, BAR, SOURCE);
    assert_eq!(head.x, Dp::ZERO);
    assert_eq!(right_end(source), BAR);
    assert!(neck.x < right_end(head) && right_end(neck) > source.x);
    for part in [head, neck, source] {
        assert_eq!((part.y, part.height), (Dp::ZERO, BAR_HEIGHT));
    }
}

#[test]
fn a_running_stream_is_thin_and_centered_between_its_ends() {
    let Stream { head, neck, source } = Stream::at(0.5, 0.0, BAR, SOURCE);
    assert_eq!(head.x, (source.x + DEPTH) / 2.0);
    assert_eq!(neck.height, THIN);
    assert_eq!(neck.y * 2.0 + neck.height, BAR_HEIGHT);
    assert!(neck.x < right_end(head) && right_end(neck) > source.x);
}

#[test]
fn shapes_stay_inside_a_bar_narrower_than_the_head() {
    let narrow = Dp::new(120.0);
    for travel in [0.0, 0.5, 1.0] {
        let Stream { head, neck, source } = Stream::at(travel, 0.0, narrow, Dp::new(100.0));
        for part in [head, neck, source] {
            assert!(part.x >= Dp::ZERO && right_end(part) <= narrow && part.width > Dp::ZERO);
        }
    }
}
