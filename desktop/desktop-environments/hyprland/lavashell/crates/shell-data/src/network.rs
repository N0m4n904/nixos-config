// SPDX-License-Identifier: GPL-3.0-only
mod device;
#[cfg(test)]
mod tests;

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use device::{DeviceKind, DeviceReading, DeviceState};
use futures_lite::Stream;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;

const NETWORK_MANAGER: &str = "org.freedesktop.NetworkManager";
const NETWORK_MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICES_PATH: &str = "/org/freedesktop/NetworkManager/Devices";
const ACTIVE_CONNECTIONS_PATH: &str = "/org/freedesktop/NetworkManager/ActiveConnection";
// NetworkManager names the absent connection with the root path.
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.html (checked 2026-12-17)
const NO_CONNECTION: &str = "/";

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    #[zbus(property)]
    fn primary_connection(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn wireless_enabled(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_wireless_enabled(&self, enabled: bool) -> zbus::Result<()>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub connected: bool,
    pub wifi: Option<Wifi>,
    pub ethernet: Option<Ethernet>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wifi {
    pub enabled: bool,
    pub connection: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ethernet {
    pub connection: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkCommand {
    SwitchWifi { enabled: bool },
}

pub async fn follow(
    system: &Connection,
    commands: impl Stream<Item = NetworkCommand>,
    report: impl Fn(Option<Network>),
) {
    match network_manager(system).await {
        Ok((manager, changes)) => {
            let read = async || network(system, &manager).await;
            let obey = async |_: &Option<Network>, command| obey(&manager, command).await;
            bus::serve(changes, commands, read, obey, report).await;
        }
        Err(failure) => {
            log::warn!("the network cannot be followed: {failure}");
            report(None);
        }
    }
}

async fn network_manager(
    system: &Connection,
) -> zbus::Result<(NetworkManagerProxy<'static>, Changes)> {
    let rules = [NETWORK_MANAGER_PATH, DEVICES_PATH, ACTIVE_CONNECTIONS_PATH].map(|path| {
        SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
            .sent_by(NETWORK_MANAGER)
            .under(path)
    });
    let changes = bus::changes(system, &rules).await?;
    let manager = NetworkManagerProxy::builder(system)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok((manager, changes))
}

async fn network(system: &Connection, manager: &NetworkManagerProxy<'_>) -> Option<Network> {
    let primary = manager.primary_connection().await.ok()?;
    let wifi_enabled = manager.wireless_enabled().await.ok()?;
    let mut devices = Vec::new();
    for path in manager.get_devices().await.ok()? {
        match device::read(system, path.clone()).await {
            Ok(reading) => devices.push(reading),
            Err(failure) => log::debug!("the network device {path} cannot be read: {failure}"),
        }
    }
    Some(summarize(
        primary.as_str() != NO_CONNECTION,
        wifi_enabled,
        devices,
    ))
}

fn summarize(connected: bool, wifi_enabled: bool, mut devices: Vec<DeviceReading>) -> Network {
    devices.retain(|device| device.state != DeviceState::Unmanaged);
    devices.sort_by(|one, other| one.interface.cmp(&other.interface));
    let connection_of = |kind| {
        (devices.iter())
            .filter(|device| device.kind == kind && device.state == DeviceState::Activated)
            .find_map(|device| device.connection.clone())
    };
    let has = |kind| devices.iter().any(|device| device.kind == kind);
    Network {
        connected,
        wifi: has(DeviceKind::Wifi).then(|| Wifi {
            enabled: wifi_enabled,
            connection: connection_of(DeviceKind::Wifi),
        }),
        ethernet: has(DeviceKind::Ethernet).then(|| Ethernet {
            connection: connection_of(DeviceKind::Ethernet),
        }),
    }
}

async fn obey(manager: &NetworkManagerProxy<'_>, command: NetworkCommand) {
    let NetworkCommand::SwitchWifi { enabled } = command;
    if let Err(failure) = manager.set_wireless_enabled(enabled).await {
        let switched = if enabled { "on" } else { "off" };
        log::warn!("Wi-Fi cannot be switched {switched}: {failure}");
    }
}
