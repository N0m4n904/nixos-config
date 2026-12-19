// SPDX-License-Identifier: GPL-3.0-only
use super::addresses::{self, Addresses, IpConfigs};
use super::wifi::{self, PendingScans};
use super::{Medium, NO_OBJECT, NetworkManagerProxy};
use crate::quantity::BitsPerSecond;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device",
    default_service = "org.freedesktop.NetworkManager"
)]
pub(super) trait Device {
    fn disconnect(&self) -> zbus::Result<()>;
    #[zbus(signal, name = "StateChanged")]
    fn state_transition(&self, new_state: u32, old_state: u32, reason: u32) -> zbus::Result<()>;
    #[zbus(property)]
    fn device_type(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn interface(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn active_connection(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn ip4_config(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn ip6_config(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn available_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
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
const STATE_FAILED: u32 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeviceState {
    Unmanaged,
    Activated,
    Failed,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct DeviceReading {
    pub medium: Option<Medium>,
    pub interface: String,
    pub state: DeviceState,
    pub connection: Option<String>,
    pub primary: bool,
    pub speed: Option<BitsPerSecond>,
    pub mac: Option<String>,
    pub addresses: Addresses,
}

pub(super) async fn read(
    system: &Connection,
    path: OwnedObjectPath,
    primary: &OwnedObjectPath,
    scans: &PendingScans,
) -> zbus::Result<DeviceReading> {
    let device = proxy(system, path.clone()).await?;
    let interface = device.interface().await?;
    let active = device.active_connection().await?;
    let connection = if active.as_str() == NO_OBJECT {
        None
    } else {
        Some(connection_name(system, active.clone()).await?)
    };
    let (medium, speed) = match device.device_type().await? {
        TYPE_ETHERNET => (
            Some(Medium::Cable),
            addresses::wired_speed(system, &path).await?,
        ),
        TYPE_WIFI => {
            let available = device.available_connections().await?;
            let wifi = wifi::read(system, &path, &interface, available, scans).await?;
            (Some(Medium::Wifi(wifi.networks)), wifi.speed)
        }
        _ => (None, None),
    };
    let configs = IpConfigs {
        ipv4: device.ip4_config().await?,
        ipv6: device.ip6_config().await?,
    };
    let mac = device.hw_address().await?;
    Ok(DeviceReading {
        medium,
        interface,
        state: DeviceState::from_wire(device.state().await?),
        connection,
        primary: active.as_str() != NO_OBJECT && active == *primary,
        speed,
        mac: (!mac.is_empty()).then_some(mac),
        addresses: addresses::read(system, configs).await?,
    })
}

pub(super) async fn disconnect(
    system: &Connection,
    manager: &NetworkManagerProxy<'_>,
    interface: &str,
) -> zbus::Result<()> {
    let path = manager.get_device_by_ip_iface(interface).await?;
    proxy(system, path).await?.disconnect().await
}

pub(super) async fn proxy(
    system: &Connection,
    path: OwnedObjectPath,
) -> zbus::Result<DeviceProxy<'static>> {
    DeviceProxy::builder(system)
        .path(path)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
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

impl DeviceState {
    pub(super) const fn from_wire(state: u32) -> Self {
        match state {
            STATE_UNMANAGED => Self::Unmanaged,
            STATE_ACTIVATED => Self::Activated,
            STATE_FAILED => Self::Failed,
            _ => Self::Other,
        }
    }
}
