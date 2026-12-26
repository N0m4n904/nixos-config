// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const BAR: Dp = Dp::new(3432.0);
const SOURCE: Dp = Dp::new(610.0);
const CLOCK_END: Dp = Dp::new(1600.0);
const BANKS: Banks = Banks {
    bar_width: BAR,
    source_width: SOURCE,
    clock_end: CLOCK_END,
};

fn right_end(rect: Rect) -> Dp {
    rect.x + rect.width
}

#[test]
fn a_closed_bar_shows_only_its_right_part() {
    let Stream { head, neck, source } = Stream::at(0.0, 0.0, BANKS);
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
    let Stream { head, neck, source } = Stream::at(1.0, 1.0, BANKS);
    assert_eq!(head.x, Dp::ZERO);
    assert_eq!(right_end(source), BAR);
    assert!(neck.x < right_end(head) && right_end(neck) > source.x);
    for part in [head, neck, source] {
        assert_eq!((part.y, part.height), (Dp::ZERO, BAR_HEIGHT));
    }
}

#[test]
fn a_bar_open_up_to_the_clock_ends_there_at_full_height() {
    let Stream { head, neck, source } = Stream::at(AT_CLOCK, 1.0, BANKS);
    assert_eq!(head.x, CLOCK_END);
    assert!(neck.x < right_end(head) && right_end(neck) > source.x);
    for part in [head, neck, source] {
        assert_eq!((part.y, part.height), (Dp::ZERO, BAR_HEIGHT));
    }
}

#[test]
fn a_running_stream_is_thin_and_halfway_between_its_ends() {
    let Stream { head, neck, source } = Stream::at(AT_CLOCK / 2.0, 0.0, BANKS);
    assert_eq!(head.x, (source.x + DEPTH + CLOCK_END) / 2.0);
    assert_eq!(neck.height, THIN);
    assert_eq!(neck.y * 2.0 + neck.height, BAR_HEIGHT);
    assert!(neck.x < right_end(head) && right_end(neck) > source.x);
}

#[test]
fn shapes_stay_inside_a_bar_narrower_than_the_head() {
    let narrow = Dp::new(120.0);
    let banks = Banks {
        bar_width: narrow,
        source_width: Dp::new(100.0),
        clock_end: Dp::new(80.0),
    };
    for travel in [0.0, 0.5, 1.0] {
        let Stream { head, neck, source } = Stream::at(travel, 0.0, banks);
        for part in [head, neck, source] {
            assert!(part.x >= Dp::ZERO && right_end(part) <= narrow && part.width > Dp::ZERO);
        }
    }
}
