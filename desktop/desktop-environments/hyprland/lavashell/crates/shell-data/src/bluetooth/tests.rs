// SPDX-License-Identifier: GPL-3.0-only
use super::{Bluetooth, Objects, bluetooth};

fn objects(adapters: &[(&str, bool)], connected_on: &[&str]) -> Objects {
    Objects {
        powered_by_adapter: (adapters.iter())
            .map(|(path, powered)| ((*path).to_owned(), *powered))
            .collect(),
        adapters_with_a_connected_device: connected_on
            .iter()
            .map(|path| (*path).to_owned())
            .collect(),
    }
}

#[test]
fn no_adapter_is_reported_as_such() {
    assert_eq!(bluetooth(&objects(&[], &[])), Bluetooth::NoAdapter);
}

#[test]
fn the_first_adapter_decides_on_or_off() {
    assert_eq!(
        bluetooth(&objects(&[("/org/bluez/hci0", true)], &[])),
        Bluetooth::On
    );
    assert_eq!(
        bluetooth(&objects(&[("/org/bluez/hci0", false)], &[])),
        Bluetooth::Off
    );
}

#[test]
fn a_device_connected_to_a_powered_adapter_counts() {
    let adapters = [("/org/bluez/hci0", false), ("/org/bluez/hci1", true)];
    assert_eq!(
        bluetooth(&objects(&adapters, &["/org/bluez/hci1"])),
        Bluetooth::Connected
    );
}

#[test]
fn a_device_on_a_powered_off_adapter_does_not_count() {
    let adapters = [("/org/bluez/hci0", false)];
    assert_eq!(
        bluetooth(&objects(&adapters, &["/org/bluez/hci0"])),
        Bluetooth::Off
    );
}
