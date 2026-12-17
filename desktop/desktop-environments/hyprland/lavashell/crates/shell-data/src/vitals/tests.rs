// SPDX-License-Identifier: GPL-3.0-only
use super::sensors::{self, Sensor};
use super::throughput::{self, Counters};
use crate::quantity::BytesPerSecond;
use std::path::PathBuf;
use std::time::Duration;

fn sensor(chip: &str, label: Option<&str>, input: &str) -> Sensor {
    Sensor {
        chip: chip.to_owned(),
        label: label.map(str::to_owned),
        input: PathBuf::from(input),
    }
}

#[test]
fn the_cpu_sensor_is_the_most_preferred_label_present() {
    let sensors = [
        sensor("k10temp", Some("Tccd1"), "/hwmon2/temp3_input"),
        sensor("k10temp", Some("Tctl"), "/hwmon2/temp1_input"),
        sensor("amdgpu", Some("edge"), "/hwmon4/temp1_input"),
    ];
    assert_eq!(sensors::pick(&sensors, sensors::CPU), Some(&sensors[1]));
}

#[test]
fn a_chip_without_the_preferred_label_offers_its_first_sensor() {
    let sensors = [
        sensor("amdgpu", Some("mem"), "/hwmon4/temp3_input"),
        sensor("nvidia", None, "/hwmon5/temp1_input"),
    ];
    assert_eq!(sensors::pick(&sensors, sensors::GPU), Some(&sensors[0]));
}

#[test]
fn no_known_chip_leaves_the_temperature_unknown() {
    let sensors = [sensor("nvme", Some("Composite"), "/hwmon1/temp1_input")];
    assert_eq!(sensors::pick(&sensors, sensors::CPU), None);
}

#[test]
fn virtual_links_stay_out_of_the_traffic_total() {
    let traffic = |received, sent| Counters { received, sent };
    let total = throughput::total(
        [
            ("enp14s0", traffic(1_000, 200)),
            ("lo", traffic(50_000, 50_000)),
            ("docker0", traffic(9_000, 9_000)),
            ("wlp15s0", traffic(500, 100)),
        ]
        .into_iter(),
    );
    assert_eq!(total, traffic(1_500, 300));
}

#[test]
fn rates_divide_the_counted_bytes_by_the_time_between_samples() {
    let (down, up) = throughput::rates(
        Counters {
            received: 10_000,
            sent: 1_000,
        },
        Counters {
            received: 15_000,
            sent: 1_400,
        },
        Duration::from_millis(500),
    );
    assert_eq!(down.map(BytesPerSecond::bytes), Some(10_000));
    assert_eq!(up.map(BytesPerSecond::bytes), Some(800));
}

#[test]
fn a_counter_that_restarted_reports_no_traffic() {
    let (down, _) = throughput::rates(
        Counters {
            received: 15_000,
            sent: 0,
        },
        Counters {
            received: 2_000,
            sent: 0,
        },
        Duration::from_secs(1),
    );
    assert_eq!(down.map(BytesPerSecond::bytes), Some(0));
}
