// SPDX-License-Identifier: GPL-3.0-only
use super::NO_CONNECTION;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Device {
    #[zbus(property)]
    fn device_type(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn interface(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn active_connection(&self) -> zbus::Result<OwnedObjectPath>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Connection.Active",
    default_service = "org.freedesktop.NetworkManager"
)]
trait ActiveConnection {
    #[zbus(property)]
    fn id(&self) -> zbus::Result<String>;
}

// NMDeviceType and NMDeviceState in nm-dbus-interface.h of NetworkManager 1.58.1 (checked 2026-12-18).
// https://networkmanager.dev/docs/api/latest/nm-dbus-types.html
const TYPE_ETHERNET: u32 = 1;
const TYPE_WIFI: u32 = 2;
const STATE_UNMANAGED: u32 = 10;
const STATE_ACTIVATED: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeviceKind {
    Ethernet,
    Wifi,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeviceState {
    Unmanaged,
    Activated,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeviceReading {
    pub kind: DeviceKind,
    pub interface: String,
    pub state: DeviceState,
    pub connection: Option<String>,
}

pub(super) async fn read(
    system: &Connection,
    path: OwnedObjectPath,
) -> zbus::Result<DeviceReading> {
    let device = DeviceProxy::builder(system)
        .path(path)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let active = device.active_connection().await?;
    let connection = if active.as_str() == NO_CONNECTION {
        None
    } else {
        Some(connection_name(system, active).await?)
    };
    Ok(DeviceReading {
        kind: DeviceKind::from_wire(device.device_type().await?),
        interface: device.interface().await?,
        state: DeviceState::from_wire(device.state().await?),
        connection,
    })
}

async fn connection_name(system: &Connection, path: OwnedObjectPath) -> zbus::Result<String> {
    ActiveConnectionProxy::builder(system)
        .path(path)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?
        .id()
        .await
}

impl DeviceKind {
    const fn from_wire(device_type: u32) -> Self {
        match device_type {
            TYPE_ETHERNET => Self::Ethernet,
            TYPE_WIFI => Self::Wifi,
            _ => Self::Other,
        }
    }
}

impl DeviceState {
    const fn from_wire(state: u32) -> Self {
        match state {
            STATE_UNMANAGED => Self::Unmanaged,
            STATE_ACTIVATED => Self::Activated,
            _ => Self::Other,
        }
    }
}
