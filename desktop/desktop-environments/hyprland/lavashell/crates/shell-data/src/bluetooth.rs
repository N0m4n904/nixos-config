// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use futures_lite::Stream;
use std::collections::{BTreeMap, HashMap};
use zbus::Connection;
use zbus::fdo::{ManagedObjects, ObjectManagerProxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

const BLUEZ: &str = "org.bluez";
const BLUEZ_OBJECTS: &str = "/org/bluez";
const OBJECT_MANAGER: &str = "org.freedesktop.DBus.ObjectManager";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";

#[zbus::proxy(interface = "org.bluez.Adapter1", default_service = "org.bluez")]
trait Adapter {
    #[zbus(property)]
    fn set_powered(&self, powered: bool) -> zbus::Result<()>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bluetooth {
    NoAdapter,
    Off,
    On,
    Connected { device: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BluetoothCommand {
    SwitchAdapter { powered: bool },
}

pub async fn follow(
    system: &Connection,
    commands: impl Stream<Item = BluetoothCommand>,
    report: impl Fn(Option<Bluetooth>),
) {
    match bluez(system).await {
        Ok((objects, changes)) => {
            let read = async || {
                let managed = objects.get_managed_objects().await.ok()?;
                Some(bluetooth(&Objects::from(managed)))
            };
            let obey = async |_: &Option<Bluetooth>, command| {
                obey(system, &objects, command).await;
            };
            bus::serve(changes, commands, read, obey, report).await;
        }
        Err(failure) => {
            log::warn!("bluetooth cannot be followed: {failure}");
            report(None);
        }
    }
}

async fn bluez(system: &Connection) -> zbus::Result<(ObjectManagerProxy<'static>, Changes)> {
    let rules = [
        SignalRule::new(OBJECT_MANAGER, "InterfacesAdded").sent_by(BLUEZ),
        SignalRule::new(OBJECT_MANAGER, "InterfacesRemoved").sent_by(BLUEZ),
        SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
            .sent_by(BLUEZ)
            .under(BLUEZ_OBJECTS),
    ];
    let changes = bus::changes(system, &rules).await?;
    let objects = ObjectManagerProxy::builder(system)
        .destination(BLUEZ)?
        .path("/")?
        .build()
        .await?;
    Ok((objects, changes))
}

// https://github.com/bluez/bluez/blob/master/doc/org.bluez.Adapter.rst and
// org.bluez.Device.rst (checked 2026-12-18)
const POWERED: &str = "Powered";
const CONNECTED: &str = "Connected";
const ADAPTER_OF_DEVICE: &str = "Adapter";
const DEVICE_NAME: &str = "Alias";

#[derive(Debug, PartialEq, Eq)]
struct Objects {
    powered_by_adapter: BTreeMap<String, bool>,
    connected_devices: BTreeMap<String, ConnectedDevice>,
}

#[derive(Debug, PartialEq, Eq)]
struct ConnectedDevice {
    adapter: String,
    name: String,
}

impl From<ManagedObjects> for Objects {
    fn from(managed: ManagedObjects) -> Self {
        let mut powered_by_adapter = BTreeMap::new();
        let mut connected_devices = BTreeMap::new();
        for (path, interfaces) in managed {
            for (interface, properties) in interfaces {
                match interface.as_str() {
                    ADAPTER => {
                        powered_by_adapter.extend([(path.to_string(), flag(&properties, POWERED))]);
                    }
                    DEVICE if flag(&properties, CONNECTED) => {
                        connected_devices.extend(
                            ConnectedDevice::from_properties(&properties)
                                .map(|device| (path.to_string(), device)),
                        );
                    }
                    _ => {}
                }
            }
        }
        Self {
            powered_by_adapter,
            connected_devices,
        }
    }
}

impl ConnectedDevice {
    fn from_properties(properties: &HashMap<String, OwnedValue>) -> Option<Self> {
        let adapter = OwnedObjectPath::try_from(properties.get(ADAPTER_OF_DEVICE)?.clone()).ok()?;
        let name = String::try_from(properties.get(DEVICE_NAME)?.clone()).ok()?;
        Some(Self {
            adapter: adapter.to_string(),
            name,
        })
    }
}

fn flag(properties: &HashMap<String, OwnedValue>, name: &str) -> bool {
    (properties.get(name)).is_some_and(|value| bool::try_from(value).unwrap_or(false))
}

impl Objects {
    fn default_adapter(&self) -> Option<(&String, bool)> {
        (self.powered_by_adapter.first_key_value()).map(|(adapter, &powered)| (adapter, powered))
    }
}

fn bluetooth(objects: &Objects) -> Bluetooth {
    let Some((_, default_powered)) = objects.default_adapter() else {
        return Bluetooth::NoAdapter;
    };
    let connected = (objects.connected_devices.values()).find(|device| {
        (objects.powered_by_adapter.get(&device.adapter)).is_some_and(|&powered| powered)
    });
    match (connected, default_powered) {
        (Some(device), _) => Bluetooth::Connected {
            device: device.name.clone(),
        },
        (None, true) => Bluetooth::On,
        (None, false) => Bluetooth::Off,
    }
}

async fn obey(system: &Connection, objects: &ObjectManagerProxy<'_>, command: BluetoothCommand) {
    let BluetoothCommand::SwitchAdapter { powered } = command;
    let switched = async {
        let managed = Objects::from(objects.get_managed_objects().await?);
        let Some((adapter, _)) = managed.default_adapter() else {
            return Ok(());
        };
        AdapterProxy::builder(system)
            .path(adapter.as_str())?
            .build()
            .await?
            .set_powered(powered)
            .await
    };
    if let Err(failure) = switched.await {
        let state = if powered { "on" } else { "off" };
        log::warn!("the Bluetooth adapter cannot be switched {state}: {failure}");
    }
}
