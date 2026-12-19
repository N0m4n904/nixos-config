// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::session::{DeviceActivity, Session};
use super::{Adapter, AdapterId, Device, DeviceId, DeviceKind, DeviceState, DeviceSwitches};
use crate::quantity::Percent;
use std::collections::{BTreeMap, HashMap};
use zbus::zvariant::{DeserializeDict, OwnedObjectPath, Type};

#[zbus::proxy(
    interface = "org.freedesktop.DBus.ObjectManager",
    default_service = "org.bluez",
    default_path = "/"
)]
pub(super) trait BluezObjects {
    fn get_managed_objects(&self) -> zbus::Result<HashMap<OwnedObjectPath, BluezInterfaces>>;
}

// https://github.com/bluez/bluez/blob/master/doc/org.bluez.Adapter.rst, org.bluez.Device.rst and
// org.bluez.Battery.rst (checked 2026-12-19)
#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(signature = "a{sa{sv}}", crate = "zbus::zvariant")]
pub(super) struct BluezInterfaces {
    #[zvariant(rename = "org.bluez.Adapter1")]
    adapter: Option<AdapterProperties>,
    #[zvariant(rename = "org.bluez.Device1")]
    device: Option<DeviceProperties>,
    #[zvariant(rename = "org.bluez.Battery1")]
    battery: Option<BatteryProperties>,
}

#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(
    signature = "a{sv}",
    rename_all = "PascalCase",
    crate = "zbus::zvariant"
)]
struct AdapterProperties {
    alias: Option<String>,
    powered: Option<bool>,
    discoverable: Option<bool>,
    discovering: Option<bool>,
}

#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(
    signature = "a{sv}",
    rename_all = "PascalCase",
    crate = "zbus::zvariant"
)]
struct DeviceProperties {
    adapter: Option<OwnedObjectPath>,
    address: Option<String>,
    alias: Option<String>,
    name: Option<String>,
    icon: Option<String>,
    connected: Option<bool>,
    paired: Option<bool>,
    bonded: Option<bool>,
    trusted: Option<bool>,
    wake_allowed: Option<bool>,
    blocked: Option<bool>,
}

#[derive(Debug, Default, DeserializeDict, Type)]
#[zvariant(
    signature = "a{sv}",
    rename_all = "PascalCase",
    crate = "zbus::zvariant"
)]
struct BatteryProperties {
    percentage: Option<u8>,
}

pub(super) fn adapters(
    objects: HashMap<OwnedObjectPath, BluezInterfaces>,
    session: &Session,
) -> Vec<Adapter> {
    let mut adapters = BTreeMap::new();
    let mut devices = Vec::new();
    for (path, interfaces) in objects {
        let path = path.into_inner();
        if let Some(properties) = interfaces.adapter {
            adapters.extend([(AdapterId(path.clone()), adapter(path.clone(), properties))]);
        }
        if let Some(properties) = interfaces.device {
            let battery = interfaces.battery.and_then(|battery| battery.percentage);
            devices.extend(device(DeviceId(path), properties, battery, session));
        }
    }
    for (adapter_id, device) in devices {
        if let Some(adapter) = adapters.get_mut(&adapter_id) {
            adapter.devices.push(device);
        }
    }
    let mut adapters: Vec<Adapter> = adapters.into_values().collect();
    for adapter in &mut adapters {
        adapter
            .devices
            .sort_by(|one, other| one.address.cmp(&other.address).then(one.id.cmp(&other.id)));
    }
    adapters
}

fn adapter(path: zbus::zvariant::ObjectPath<'static>, properties: AdapterProperties) -> Adapter {
    Adapter {
        name: properties.alias.unwrap_or_else(|| path.to_string()),
        id: AdapterId(path),
        powered: properties.powered.unwrap_or(false),
        discoverable: properties.discoverable.unwrap_or(false),
        discovering: properties.discovering.unwrap_or(false),
        devices: Vec::new(),
    }
}

fn device(
    id: DeviceId,
    properties: DeviceProperties,
    battery: Option<u8>,
    session: &Session,
) -> Option<(AdapterId, Device)> {
    let adapter = AdapterId(properties.adapter?.into_inner());
    let address = properties.address?;
    let paired = properties.paired.unwrap_or(false);
    let state = DeviceState::of(
        properties.connected.unwrap_or(false),
        paired,
        session.activity(&id),
    );
    let device = Device {
        name: properties.alias.unwrap_or_else(|| address.clone()),
        device_name: properties.name,
        kind: (properties.icon.as_deref()).map_or(DeviceKind::Other, DeviceKind::from_icon),
        icon: properties.icon,
        state,
        paired,
        bonded: properties.bonded.unwrap_or(false),
        switches: DeviceSwitches {
            trusted: properties.trusted.unwrap_or(false),
            wake_allowed: properties.wake_allowed.unwrap_or(false),
            blocked: properties.blocked.unwrap_or(false),
        },
        battery: battery.and_then(|percentage| Percent::new(f64::from(percentage))),
        failure: session.failure(&id),
        address,
        id,
    };
    Some((adapter, device))
}

impl DeviceKind {
    // The icon names BlueZ derives in class_to_icon() and gap_appearance_to_icon().
    // https://github.com/bluez/bluez/blob/master/src/dbus-common.c (checked 2026-12-19)
    fn from_icon(icon: &str) -> Self {
        match icon {
            "audio-headset" | "audio-headphones" => Self::Headphones,
            "audio-card" => Self::Speaker,
            "input-keyboard" => Self::Keyboard,
            "input-mouse" => Self::Mouse,
            "input-gaming" => Self::GameController,
            "phone" => Self::Phone,
            "computer" => Self::Computer,
            _ => Self::Other,
        }
    }
}

impl DeviceState {
    fn of(connected: bool, paired: bool, activity: Option<DeviceActivity>) -> Self {
        match (activity, connected) {
            (Some(DeviceActivity::Disconnecting), true) => Self::Disconnecting,
            (Some(DeviceActivity::Connecting), false) => Self::Connecting,
            (_, true) => Self::Connected,
            (Some(DeviceActivity::Pairing), false) => Self::Pairing,
            (_, false) if paired => Self::Paired,
            (_, false) => Self::Available,
        }
    }
}
