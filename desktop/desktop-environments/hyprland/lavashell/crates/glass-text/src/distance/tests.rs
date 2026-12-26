// SPDX-License-Identifier: GPL-3.0-only
use super::to_outside;
use crate::plane::Plane;

fn distance_to_nearest_outside(shape: &Plane, x: u16, y: u16) -> f32 {
    let places = (0..shape.height).flat_map(|y| (0..shape.width).map(move |x| (x, y)));
    places
        .filter(|&(x, y)| shape.at(x, y) < 0.5)
        .map(|(other_x, other_y)| {
            (f32::from(other_x) - f32::from(x)).hypot(f32::from(other_y) - f32::from(y))
        })
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn every_pixel_of_a_ring_knows_how_far_the_nearest_outside_pixel_is() {
    let ring = Plane::from_fn(40, 31, |x, y| {
        let from_middle = (f32::from(x) - 19.0).hypot(f32::from(y) - 15.0);
        if (5.0..13.0).contains(&from_middle) {
            1.0
        } else {
            0.0
        }
    });
    let distances = to_outside(&ring, |cell| cell > 0.5);
    for y in 0..ring.height {
        for x in 0..ring.width {
            let expected = distance_to_nearest_outside(&ring, x, y);
            let found = distances.at(x, y);
            assert!(
                (found - expected).abs() < 1e-3,
                "{x},{y}: {found} instead of {expected}"
            );
        }
    }
}
