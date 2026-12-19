// SPDX-License-Identifier: GPL-3.0-only
use super::super::session::{DeviceActivity, Session};
use super::super::{DeviceId, DeviceKind, DeviceState};
use super::{AdapterProperties, BatteryProperties, BluezInterfaces, DeviceProperties, adapters};
use crate::quantity::Percent;
use std::collections::HashMap;
use zbus::zvariant::OwnedObjectPath;

const ADAPTER: &str = "/org/bluez/hci0";
const HEADPHONES: &str = "/org/bluez/hci0/dev_AC_80_0A_3B_5E_11";
const SPEAKER: &str = "/org/bluez/hci0/dev_F8_5C_7D_12_9A_40";

type TestResult = Result<(), zbus::zvariant::Error>;

fn path(path: &str) -> Result<OwnedObjectPath, zbus::zvariant::Error> {
    OwnedObjectPath::try_from(path)
}

fn powered_adapter() -> BluezInterfaces {
    BluezInterfaces {
        adapter: Some(AdapterProperties {
            alias: Some("triceratops".to_owned()),
            powered: Some(true),
            ..AdapterProperties::default()
        }),
        ..BluezInterfaces::default()
    }
}

fn device(
    address: &str,
    connected: bool,
    paired: bool,
) -> Result<DeviceProperties, zbus::zvariant::Error> {
    Ok(DeviceProperties {
        adapter: Some(path(ADAPTER)?),
        address: Some(address.to_owned()),
        alias: Some(address.to_owned()),
        connected: Some(connected),
        paired: Some(paired),
        ..DeviceProperties::default()
    })
}

#[test]
fn devices_are_listed_under_their_adapter_by_address_with_their_battery() -> TestResult {
    let headphones = BluezInterfaces {
        device: Some(device("AC:80:0A:3B:5E:11", true, true)?),
        battery: Some(BatteryProperties {
            percentage: Some(80),
        }),
        ..BluezInterfaces::default()
    };
    let speaker = BluezInterfaces {
        device: Some(device("F8:5C:7D:12:9A:40", false, false)?),
        ..BluezInterfaces::default()
    };
    let objects = HashMap::from([
        (path(SPEAKER)?, speaker),
        (path(ADAPTER)?, powered_adapter()),
        (path(HEADPHONES)?, headphones),
    ]);
    let read = adapters(objects, &Session::default());
    let names: Vec<_> = read.iter().map(|adapter| adapter.name.as_str()).collect();
    assert_eq!(names, ["triceratops"]);
    let states: Vec<_> = (read.iter().flat_map(|adapter| &adapter.devices))
        .map(|device| (device.address.as_str(), device.state, device.battery))
        .collect();
    assert_eq!(
        states,
        [
            (
                "AC:80:0A:3B:5E:11",
                DeviceState::Connected,
                Percent::new(80.0)
            ),
            ("F8:5C:7D:12:9A:40", DeviceState::Available, None),
        ]
    );
    Ok(())
}

#[test]
fn a_device_without_its_adapter_is_left_out() -> TestResult {
    let speaker = BluezInterfaces {
        device: Some(device("F8:5C:7D:12:9A:40", false, false)?),
        ..BluezInterfaces::default()
    };
    let read = adapters(
        HashMap::from([(path(SPEAKER)?, speaker)]),
        &Session::default(),
    );
    assert_eq!(read, []);
    Ok(())
}

#[test]
fn a_running_call_shows_in_the_device_state() -> TestResult {
    let mut session = Session::default();
    session.begin(
        DeviceId(path(SPEAKER)?.into_inner()),
        DeviceActivity::Pairing,
    );
    let speaker = BluezInterfaces {
        device: Some(device("F8:5C:7D:12:9A:40", false, false)?),
        ..BluezInterfaces::default()
    };
    let objects = HashMap::from([
        (path(ADAPTER)?, powered_adapter()),
        (path(SPEAKER)?, speaker),
    ]);
    let read = adapters(objects, &session);
    let states: Vec<_> = (read.iter().flat_map(|adapter| &adapter.devices))
        .map(|device| device.state)
        .collect();
    assert_eq!(states, [DeviceState::Pairing]);
    Ok(())
}

#[test]
fn connecting_and_disconnecting_show_only_while_they_change_something() {
    let cases = [
        (
            Some(DeviceActivity::Connecting),
            false,
            DeviceState::Connecting,
        ),
        (
            Some(DeviceActivity::Connecting),
            true,
            DeviceState::Connected,
        ),
        (
            Some(DeviceActivity::Disconnecting),
            true,
            DeviceState::Disconnecting,
        ),
        (
            Some(DeviceActivity::Disconnecting),
            false,
            DeviceState::Paired,
        ),
        (None, false, DeviceState::Paired),
    ];
    for (activity, connected, shown) in cases {
        assert_eq!(
            DeviceState::of(connected, true, activity),
            shown,
            "{activity:?} {connected}"
        );
    }
}

#[test]
fn the_bluez_icon_names_the_kind_of_device() {
    let kinds = [
        ("audio-headphones", DeviceKind::Headphones),
        ("audio-card", DeviceKind::Speaker),
        ("input-mouse", DeviceKind::Mouse),
        ("input-gaming", DeviceKind::GameController),
        ("printer", DeviceKind::Other),
    ];
    for (icon, kind) in kinds {
        assert_eq!(DeviceKind::from_icon(icon), kind, "{icon}");
    }
}
