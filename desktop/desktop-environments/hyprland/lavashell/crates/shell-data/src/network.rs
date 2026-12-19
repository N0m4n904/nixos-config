// SPDX-License-Identifier: GPL-3.0-only
mod addresses;
mod device;
#[cfg(test)]
mod tests;
mod wifi;

pub use addresses::{Addresses, Destination, Route};
pub use wifi::{
    JoinAttempt, JoinFailure, JoinOutcome, JoinRequest, Passphrase, WifiBand, WifiGeneration,
    WifiNetwork, WifiNetworks, WifiSecurity,
};

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use crate::quantity::BitsPerSecond;
use async_channel::{SendError, Sender};
use device::{DeviceReading, DeviceState};
use futures_lite::{Stream, future};
use wifi::{NewConnection, PendingScans};
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

const NETWORK_MANAGER: &str = "org.freedesktop.NetworkManager";
const NETWORK_MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICES_PATH: &str = "/org/freedesktop/NetworkManager/Devices";
const ACTIVE_CONNECTIONS_PATH: &str = "/org/freedesktop/NetworkManager/ActiveConnection";
const IP4_CONFIGS_PATH: &str = "/org/freedesktop/NetworkManager/IP4Config";
const IP6_CONFIGS_PATH: &str = "/org/freedesktop/NetworkManager/IP6Config";
const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
// NetworkManager names an absent object, such as no connection, with the root path.
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.html (checked 2026-12-17)
const NO_OBJECT: &str = "/";

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    fn get_device_by_ip_iface(&self, iface: &str) -> zbus::Result<OwnedObjectPath>;
    fn activate_connection(
        &self,
        connection: &ObjectPath<'_>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<OwnedObjectPath>;
    fn add_and_activate_connection(
        &self,
        connection: &NewConnection,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<(OwnedObjectPath, OwnedObjectPath)>;
    #[zbus(property)]
    fn primary_connection(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn wireless_enabled(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_wireless_enabled(&self, enabled: bool) -> zbus::Result<()>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub connected: bool,
    pub wifi: Option<Wifi>,
    pub ethernet: Option<Ethernet>,
    pub devices: Vec<Device>,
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

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub interface: String,
    pub medium: Medium,
    pub connected: bool,
    pub connection: Option<String>,
    pub primary: bool,
    pub speed: Option<BitsPerSecond>,
    pub mac: Option<String>,
    pub addresses: Addresses,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Medium {
    Cable,
    Wifi(WifiNetworks),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetworkCommand {
    SwitchWifi { enabled: bool },
    Scan { interface: String },
    Join(JoinRequest),
    Disconnect { interface: String },
}

#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Bus(#[from] zbus::Error),
    #[error("Wi-Fi joins are no longer carried out")]
    JoinsStopped(#[from] SendError<JoinRequest>),
}

struct NetworkManagerAccess<'a> {
    system: &'a Connection,
    manager: NetworkManagerProxy<'static>,
    scans: PendingScans,
}

pub async fn follow(
    system: &Connection,
    commands: impl Stream<Item = NetworkCommand>,
    report: impl Fn(Option<Network>),
    report_join: impl Fn(JoinAttempt),
) {
    match network_manager(system).await {
        Ok((manager, changes)) => {
            let access = NetworkManagerAccess {
                system,
                manager,
                scans: PendingScans::default(),
            };
            let (joins, join_requests) = async_channel::unbounded();
            let read = async || access.network().await;
            let obey = async |_: &Option<Network>, command| access.obey(&joins, command).await;
            let served = bus::serve(changes, commands, read, obey, report);
            let joined = wifi::follow_joins(system, &access.manager, join_requests, report_join);
            future::or(served, joined).await;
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
    let property_rules = [
        NETWORK_MANAGER_PATH,
        DEVICES_PATH,
        ACTIVE_CONNECTIONS_PATH,
        IP4_CONFIGS_PATH,
        IP6_CONFIGS_PATH,
    ]
    .map(|path| {
        SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
            .sent_by(NETWORK_MANAGER)
            .under(path)
    });
    let settings_rules = ["NewConnection", "ConnectionRemoved"]
        .map(|member| SignalRule::new(SETTINGS, member).sent_by(NETWORK_MANAGER));
    let rules: Vec<SignalRule> = property_rules.into_iter().chain(settings_rules).collect();
    let changes = bus::changes(system, &rules).await?;
    let manager = NetworkManagerProxy::builder(system)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok((manager, changes))
}

impl NetworkManagerAccess<'_> {
    async fn network(&self) -> Option<Network> {
        let primary = self.manager.primary_connection().await.ok()?;
        let wifi_enabled = self.manager.wireless_enabled().await.ok()?;
        let mut devices = Vec::new();
        for path in self.manager.get_devices().await.ok()? {
            match device::read(self.system, path.clone(), &primary, &self.scans).await {
                Ok(reading) => devices.push(reading),
                Err(failure) => log::debug!("the network device {path} cannot be read: {failure}"),
            }
        }
        Some(summarize(
            primary.as_str() != NO_OBJECT,
            wifi_enabled,
            devices,
        ))
    }

    async fn obey(&self, joins: &Sender<JoinRequest>, command: NetworkCommand) {
        let described = format!("{command:?}");
        if let Err(failure) = self.carry_out(joins, command).await {
            log::warn!("{described} cannot be carried out: {failure}");
        }
    }

    async fn carry_out(
        &self,
        joins: &Sender<JoinRequest>,
        command: NetworkCommand,
    ) -> Result<(), CommandError> {
        let (system, manager) = (self.system, &self.manager);
        match command {
            NetworkCommand::SwitchWifi { enabled } => manager.set_wireless_enabled(enabled).await?,
            NetworkCommand::Scan { interface } => {
                wifi::scan(system, manager, interface, &self.scans).await?;
            }
            NetworkCommand::Join(request) => joins.send(request).await?,
            NetworkCommand::Disconnect { interface } => {
                device::disconnect(system, manager, &interface).await?;
            }
        }
        Ok(())
    }
}

fn summarize(connected: bool, wifi_enabled: bool, readings: Vec<DeviceReading>) -> Network {
    let mut devices: Vec<Device> = (readings.into_iter())
        .filter(|reading| reading.state != DeviceState::Unmanaged)
        .filter_map(DeviceReading::into_device)
        .collect();
    devices.sort_by(|one, other| one.interface.cmp(&other.interface));
    let is_wifi = |device: &&Device| matches!(device.medium, Medium::Wifi(_));
    let is_cable = |device: &&Device| matches!(device.medium, Medium::Cable);
    let connection_of = |is_kind: &dyn Fn(&&Device) -> bool| {
        (devices.iter())
            .filter(|device| is_kind(device) && device.connected)
            .find_map(|device| device.connection.clone())
    };
    Network {
        connected,
        wifi: devices.iter().any(|device| is_wifi(&device)).then(|| Wifi {
            enabled: wifi_enabled,
            connection: connection_of(&is_wifi),
        }),
        ethernet: devices
            .iter()
            .any(|device| is_cable(&device))
            .then(|| Ethernet {
                connection: connection_of(&is_cable),
            }),
        devices,
    }
}

impl DeviceReading {
    fn into_device(self) -> Option<Device> {
        Some(Device {
            medium: self.medium?,
            interface: self.interface,
            connected: self.state == DeviceState::Activated,
            connection: self.connection,
            primary: self.primary,
            speed: self.speed,
            mac: self.mac,
            addresses: self.addresses,
        })
    }
}
