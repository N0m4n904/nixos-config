// SPDX-License-Identifier: GPL-3.0-only
use super::device::{DeviceReading, DeviceState};
use super::{Addresses, Ethernet, Medium, Wifi, WifiNetworks, summarize};

#[derive(Clone, Copy)]
enum DeviceKind {
    Ethernet,
    Wifi,
    Other,
}

fn device(
    kind: DeviceKind,
    interface: &str,
    state: DeviceState,
    connection: Option<&str>,
) -> DeviceReading {
    DeviceReading {
        medium: match kind {
            DeviceKind::Ethernet => Some(Medium::Cable),
            DeviceKind::Wifi => Some(Medium::Wifi(WifiNetworks::default())),
            DeviceKind::Other => None,
        },
        interface: interface.to_owned(),
        state,
        connection: connection.map(str::to_owned),
        primary: false,
        speed: None,
        mac: None,
        addresses: Addresses::default(),
    }
}

#[test]
fn wired_and_wireless_devices_report_their_active_connections() {
    let devices = vec![
        device(
            DeviceKind::Wifi,
            "wlp9s0",
            DeviceState::Activated,
            Some("FRITZ!Box 7590 KL"),
        ),
        device(
            DeviceKind::Ethernet,
            "enp14s0",
            DeviceState::Activated,
            Some("Wired connection 1"),
        ),
    ];
    let network = summarize(true, true, devices);
    assert!(network.connected);
    assert_eq!(
        network.wifi,
        Some(Wifi {
            enabled: true,
            connection: Some("FRITZ!Box 7590 KL".to_owned()),
        })
    );
    assert_eq!(
        network.ethernet,
        Some(Ethernet {
            connection: Some("Wired connection 1".to_owned()),
        })
    );
}

#[test]
fn a_machine_without_wireless_devices_has_no_wifi() {
    let devices = vec![device(
        DeviceKind::Ethernet,
        "enp14s0",
        DeviceState::Other,
        None,
    )];
    let network = summarize(false, true, devices);
    assert_eq!(network.wifi, None);
    assert_eq!(network.ethernet, Some(Ethernet { connection: None }));
}

#[test]
fn unmanaged_and_virtual_devices_are_left_out() {
    let devices = vec![
        device(
            DeviceKind::Ethernet,
            "enp15s0",
            DeviceState::Unmanaged,
            None,
        ),
        device(
            DeviceKind::Other,
            "veth3f2a",
            DeviceState::Activated,
            Some("veth3f2a"),
        ),
    ];
    let network = summarize(false, false, devices);
    assert_eq!(network.ethernet, None);
    assert_eq!(network.wifi, None);
    assert_eq!(network.devices, Vec::new());
}

#[test]
fn switched_off_wifi_keeps_its_device() {
    let devices = vec![device(DeviceKind::Wifi, "wlp9s0", DeviceState::Other, None)];
    assert_eq!(
        summarize(false, false, devices).wifi,
        Some(Wifi {
            enabled: false,
            connection: None,
        })
    );
}

#[test]
fn the_first_interface_by_name_wins_among_active_devices() {
    let devices = vec![
        device(
            DeviceKind::Ethernet,
            "enp9s0",
            DeviceState::Activated,
            Some("Dock"),
        ),
        device(
            DeviceKind::Ethernet,
            "enp14s0",
            DeviceState::Activated,
            Some("Wired connection 1"),
        ),
    ];
    assert_eq!(
        summarize(true, false, devices).ethernet,
        Some(Ethernet {
            connection: Some("Wired connection 1".to_owned()),
        })
    );
}

#[test]
fn devices_are_listed_by_interface_name() {
    let devices = vec![
        device(DeviceKind::Wifi, "wlp15s0", DeviceState::Other, None),
        device(
            DeviceKind::Ethernet,
            "enp14s0",
            DeviceState::Activated,
            Some("Wired connection 1"),
        ),
    ];
    let listed: Vec<(String, bool)> = (summarize(true, true, devices).devices.into_iter())
        .map(|device| (device.interface, device.connected))
        .collect();
    assert_eq!(
        listed,
        vec![("enp14s0".to_owned(), true), ("wlp15s0".to_owned(), false)]
    );
}
