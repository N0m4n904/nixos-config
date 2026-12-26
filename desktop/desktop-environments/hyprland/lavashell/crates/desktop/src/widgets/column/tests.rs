// SPDX-License-Identifier: GPL-3.0-only
use super::{ColumnContent, MeterTone, contents};
use hyprland_shell_data::disks::Disk;
use hyprland_shell_data::quantity::{BytesPerSecond, Celsius, Fraction, Gigahertz, Usage};
use hyprland_shell_data::vitals::Vitals;
use lavashell::prelude::Color;
use std::time::Duration;

const GIBIBYTE: u64 = 1 << 30;

fn busy_computer() -> Vitals {
    let rate = |bytes| BytesPerSecond::over(bytes, Duration::from_secs(1));
    Vitals {
        cpu_temperature: Some(Celsius::from_millidegrees(91_400)),
        gpu_temperature: Some(Celsius::from_millidegrees(46_000)),
        cpu_load: Fraction::of(53, 100),
        gpu_load: Fraction::of(30, 100),
        gpu_memory: Usage::of_bytes(3 * GIBIBYTE, 24 * GIBIBYTE),
        memory: Usage::of_bytes(21 * GIBIBYTE, 62 * GIBIBYTE),
        frequency: Some(Gigahertz::from_megahertz(4_900.0)),
        downstream: rate(11_800_000),
        upstream: rate(1_300_000),
    }
}

fn texts(column: &ColumnContent) -> (Option<&str>, Vec<&str>) {
    let details = column.details.iter().map(|detail| detail.text.as_str());
    (column.number.as_deref(), details.collect())
}

#[test]
fn every_column_shows_its_number_and_its_details() {
    let disk = Usage::of_bytes(94, 100).map(|usage| Disk {
        name: "SteamLibrary".to_owned(),
        usage,
    });
    let columns = contents(Some(&busy_computer()), disk.as_ref());
    assert_eq!(
        columns.iter().map(texts).collect::<Vec<_>>(),
        [
            (Some("53%"), vec!["91 °C", "4.90 GHz"]),
            (Some("30%"), vec!["46 °C", "3.0 / 24 GiB"]),
            (Some("34%"), vec!["21.0 / 62 GiB"]),
            (Some("11.8"), vec!["↑ 1.3 MB/s"]),
            (Some("94%"), vec!["SteamLibrary"]),
        ]
    );
    let tones: Vec<_> = (columns.iter())
        .map(|column| column.meter.map(|(_, tone)| tone))
        .collect();
    let plain = Some(MeterTone::Plain);
    assert_eq!(tones, [plain, plain, plain, None, Some(MeterTone::Warning)]);
}

#[test]
fn a_quiet_network_reads_in_kilobytes() {
    let rate = |bytes| BytesPerSecond::over(bytes, Duration::from_secs(1));
    let quiet = Vitals {
        downstream: rate(12_300),
        upstream: rate(900),
        ..Vitals::default()
    };
    let columns = contents(Some(&quiet), None);
    let network = columns.iter().find(|column| column.label == "Network");
    assert_eq!(network.map(texts), Some((Some("12.3"), vec!["↑ 0.9 KB/s"])));
    assert_eq!(network.and_then(|column| column.unit), Some("KB/s"));
    assert_eq!(network.and_then(|column| column.arrow), Some("↓"));
}

#[test]
fn only_a_hot_part_is_colored() {
    let columns = contents(Some(&busy_computer()), None);
    let colored: Vec<_> = (columns.iter())
        .flat_map(|column| &column.details)
        .filter(|detail| detail.ink != Color::WHITE)
        .map(|detail| detail.text.as_str())
        .collect();
    assert_eq!(colored, ["91 °C"]);
}

#[test]
fn a_computer_without_a_readable_graphics_card_has_no_column_for_it() {
    let labels: Vec<_> = (contents(Some(&Vitals::default()), None).iter())
        .map(|column| column.label)
        .collect();
    assert_eq!(labels, ["CPU", "Network"]);
}
