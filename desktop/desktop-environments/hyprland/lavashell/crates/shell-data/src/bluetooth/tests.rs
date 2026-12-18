// SPDX-License-Identifier: GPL-3.0-only
use super::{Bluetooth, ConnectedDevice, Objects, bluetooth};

const HEADPHONES: &str = "Sony WH-1000XM4";

fn objects(adapters: &[(&str, bool)], connected: &[(&str, &str, &str)]) -> Objects {
    Objects {
        powered_by_adapter: (adapters.iter())
            .map(|(path, powered)| ((*path).to_owned(), *powered))
            .collect(),
        connected_devices: (connected.iter())
            .map(|(path, adapter, name)| {
                let device = ConnectedDevice {
                    adapter: (*adapter).to_owned(),
                    name: (*name).to_owned(),
                };
                ((*path).to_owned(), device)
            })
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
fn a_device_connected_to_a_powered_adapter_is_named() {
    let adapters = [("/org/bluez/hci0", false), ("/org/bluez/hci1", true)];
    let connected = [("/org/bluez/hci1/dev_AC_80", "/org/bluez/hci1", HEADPHONES)];
    assert_eq!(
        bluetooth(&objects(&adapters, &connected)),
        Bluetooth::Connected {
            device: HEADPHONES.to_owned()
        }
    );
}

#[test]
fn a_device_on_a_powered_off_adapter_does_not_count() {
    let adapters = [("/org/bluez/hci0", false)];
    let connected = [("/org/bluez/hci0/dev_AC_80", "/org/bluez/hci0", HEADPHONES)];
    assert_eq!(bluetooth(&objects(&adapters, &connected)), Bluetooth::Off);
}

#[test]
fn the_first_connected_device_by_path_is_named() {
    let adapters = [("/org/bluez/hci0", true)];
    let connected = [
        (
            "/org/bluez/hci0/dev_F4_12",
            "/org/bluez/hci0",
            "MX Master 3S",
        ),
        ("/org/bluez/hci0/dev_AC_80", "/org/bluez/hci0", HEADPHONES),
    ];
    assert_eq!(
        bluetooth(&objects(&adapters, &connected)),
        Bluetooth::Connected {
            device: HEADPHONES.to_owned()
        }
    );
}
