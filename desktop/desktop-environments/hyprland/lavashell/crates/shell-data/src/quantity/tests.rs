// SPDX-License-Identifier: GPL-3.0-only
use super::Fraction;

#[test]
fn a_unit_value_inside_zero_to_one_becomes_a_fraction() {
    assert_eq!(Fraction::from_unit(0.62), Fraction::of(62, 100));
    assert_eq!(Fraction::from_unit(1.0), Fraction::of(1, 1));
    assert_eq!(Fraction::from_unit(0.0), Fraction::of(0, 1));
}

#[test]
fn a_unit_value_outside_zero_to_one_is_refused() {
    assert_eq!(Fraction::from_unit(-0.01), None);
    assert_eq!(Fraction::from_unit(1.01), None);
    assert_eq!(Fraction::from_unit(f64::NAN), None);
}

#[test]
fn a_fraction_takes_its_part_of_a_whole() {
    let quarter = Fraction::of(1, 4);
    assert_eq!(
        quarter.and_then(|quarter| quarter.part_of(65_536)),
        Some(16_384)
    );
}
