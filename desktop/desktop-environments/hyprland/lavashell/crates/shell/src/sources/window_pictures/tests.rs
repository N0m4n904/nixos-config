// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::num::NonZeroU32;

fn wanted(window: u64, width: NonZeroU32) -> WantedPicture {
    WantedPicture {
        window: WindowAddress::from(window),
        bounds: PictureBounds {
            width,
            height: NonZeroU32::MIN,
        },
    }
}

#[test]
fn newly_wanted_pictures_come_first_and_replace_earlier_wishes_for_the_same_window() {
    let (small, large) = (NonZeroU32::MIN, NonZeroU32::MAX);
    let mut waiting = VecDeque::from([wanted(1, small), wanted(2, small)]);
    put_first(vec![wanted(3, large), wanted(1, large)], &mut waiting);
    assert_eq!(
        waiting,
        [wanted(3, large), wanted(1, large), wanted(2, small)]
    );
}
