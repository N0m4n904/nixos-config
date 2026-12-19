// SPDX-License-Identifier: GPL-3.0-only
use super::super::fixtures::{HEADPHONES, adapter, device};
use super::super::{Device, DeviceState, NotAnObjectPath};

fn names(group: &[&Device]) -> Vec<String> {
    group.iter().map(|device| device.name.clone()).collect()
}

#[test]
fn devices_are_grouped_by_connection_then_pairing() -> Result<(), NotAnObjectPath> {
    let devices = vec![
        device("F8:5C:7D:12:9A:40", "JBL Flip 6", DeviceState::Available)?,
        device(
            "C2:11:5A:7B:01:FE",
            "Xbox Wireless Controller",
            DeviceState::Paired,
        )?,
        device("AC:80:0A:3B:5E:11", HEADPHONES, DeviceState::Connected)?,
        device("D4:61:9D:20:33:7A", "mx master 3S", DeviceState::Paired)?,
    ];
    let adapter = adapter("/org/bluez/hci0", true, devices)?;
    let groups = adapter.device_groups();
    assert_eq!(names(&groups.connected), [HEADPHONES]);
    assert_eq!(
        names(&groups.paired),
        ["mx master 3S", "Xbox Wireless Controller"]
    );
    assert_eq!(names(&groups.available), ["JBL Flip 6"]);
    Ok(())
}

#[test]
fn available_devices_with_a_name_come_before_bare_addresses() -> Result<(), NotAnObjectPath> {
    let mut bare = device(
        "0A:1B:2C:3D:4E:5F",
        "0A-1B-2C-3D-4E-5F",
        DeviceState::Available,
    )?;
    bare.device_name = None;
    let named = device("F8:5C:7D:12:9A:40", "JBL Flip 6", DeviceState::Available)?;
    let adapter = adapter("/org/bluez/hci0", true, vec![bare, named])?;
    assert_eq!(
        names(&adapter.device_groups().available),
        ["JBL Flip 6", "0A-1B-2C-3D-4E-5F"]
    );
    Ok(())
}

#[test]
fn a_connecting_paired_device_stays_with_the_paired() -> Result<(), NotAnObjectPath> {
    let mut mouse = device("D4:61:9D:20:33:7A", "MX Master 3S", DeviceState::Connecting)?;
    mouse.paired = true;
    let adapter = adapter("/org/bluez/hci0", true, vec![mouse])?;
    assert_eq!(names(&adapter.device_groups().paired), ["MX Master 3S"]);
    Ok(())
}
