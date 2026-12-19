// SPDX-License-Identifier: GPL-3.0-only
use super::{
    Adapter, AdapterId, Device, DeviceId, DeviceKind, DeviceState, DeviceSwitches, NotAnObjectPath,
};

pub const HEADPHONES: &str = "WH-1000XM5";

pub fn adapter(
    path: &str,
    powered: bool,
    devices: Vec<Device>,
) -> Result<Adapter, NotAnObjectPath> {
    Ok(Adapter {
        id: path.parse::<AdapterId>()?,
        name: "triceratops".to_owned(),
        powered,
        discoverable: false,
        discovering: false,
        devices,
    })
}

pub fn device(address: &str, name: &str, state: DeviceState) -> Result<Device, NotAnObjectPath> {
    let path = format!("/org/bluez/hci0/dev_{}", address.replace(':', "_"));
    Ok(Device {
        id: path.parse::<DeviceId>()?,
        address: address.to_owned(),
        name: name.to_owned(),
        device_name: Some(name.to_owned()),
        icon: None,
        kind: DeviceKind::Other,
        state,
        paired: matches!(
            state,
            DeviceState::Connected | DeviceState::Disconnecting | DeviceState::Paired
        ),
        bonded: false,
        switches: DeviceSwitches::default(),
        battery: None,
        failure: None,
    })
}
