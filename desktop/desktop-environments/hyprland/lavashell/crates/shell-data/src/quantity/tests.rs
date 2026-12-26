// SPDX-License-Identifier: GPL-3.0-only
use super::{BytesPerSecond, Fraction, Gigahertz, Usage};
use std::time::Duration;

fn readable(bytes: u64) -> Option<String> {
    let rate = BytesPerSecond::over(bytes, Duration::from_secs(1))?;
    Some(rate.readable().to_string())
}

#[test]
fn rates_below_a_megabyte_read_in_kilobytes() {
    assert_eq!(readable(180_049).as_deref(), Some("180.0 KB/s"));
    assert_eq!(readable(999_960).as_deref(), Some("1000.0 KB/s"));
}

#[test]
fn rates_from_a_megabyte_on_read_in_megabytes() {
    assert_eq!(readable(2_449_999).as_deref(), Some("2.4 MB/s"));
    assert_eq!(readable(2_450_000).as_deref(), Some("2.5 MB/s"));
}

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

#[test]
fn a_frequency_reads_in_hundredths_of_a_gigahertz() {
    assert_eq!(Gigahertz::from_megahertz(3_412.5).to_string(), "3.41 GHz");
}

#[test]
fn more_bytes_used_than_there_are_is_no_usage() {
    assert_eq!(Usage::of_bytes(3, 2), None);
    let half = Usage::of_bytes(1 << 30, 1 << 31);
    assert_eq!(half.map(Usage::share), Fraction::of(1, 2));
    assert_eq!(half.and_then(Usage::used_gibibytes), Some(1.0));
}
