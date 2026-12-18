// SPDX-License-Identifier: GPL-3.0-only
use super::device::{DeviceKind, DeviceReading, DeviceState};
use super::{Ethernet, Network, Wifi, summarize};

fn device(
    kind: DeviceKind,
    interface: &str,
    state: DeviceState,
    connection: Option<&str>,
) -> DeviceReading {
    DeviceReading {
        kind,
        interface: interface.to_owned(),
        state,
        connection: connection.map(str::to_owned),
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
    assert_eq!(
        summarize(true, true, devices),
        Network {
            connected: true,
            wifi: Some(Wifi {
                enabled: true,
                connection: Some("FRITZ!Box 7590 KL".to_owned()),
            }),
            ethernet: Some(Ethernet {
                connection: Some("Wired connection 1".to_owned()),
            }),
        }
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
