// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use zbus::Connection;
use zbus::fdo::{ManagedObjects, ObjectManagerProxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

const BLUEZ: &str = "org.bluez";
const BLUEZ_OBJECTS: &str = "/org/bluez";
const OBJECT_MANAGER: &str = "org.freedesktop.DBus.ObjectManager";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bluetooth {
    NoAdapter,
    Off,
    On,
    Connected,
}

pub async fn follow(system: &Connection, report: impl Fn(Option<Bluetooth>)) {
    match bluez(system).await {
        Ok((objects, changes)) => {
            let read = async || {
                let managed = objects.get_managed_objects().await.ok()?;
                Some(bluetooth(&Objects::from(managed)))
            };
            bus::report_each_change(changes, read, report).await;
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
// org.bluez.Device.rst (checked 2026-12-17)
const POWERED: &str = "Powered";
const CONNECTED: &str = "Connected";
const ADAPTER_OF_DEVICE: &str = "Adapter";

#[derive(Debug, PartialEq, Eq)]
struct Objects {
    powered_by_adapter: BTreeMap<String, bool>,
    adapters_with_a_connected_device: BTreeSet<String>,
}

impl From<ManagedObjects> for Objects {
    fn from(managed: ManagedObjects) -> Self {
        let mut powered_by_adapter = BTreeMap::new();
        let mut adapters_with_a_connected_device = BTreeSet::new();
        for (path, interfaces) in managed {
            for (interface, properties) in interfaces {
                match interface.as_str() {
                    ADAPTER => {
                        powered_by_adapter.extend([(path.to_string(), flag(&properties, POWERED))]);
                    }
                    DEVICE if flag(&properties, CONNECTED) => {
                        adapters_with_a_connected_device.extend(
                            (properties.get(ADAPTER_OF_DEVICE))
                                .and_then(|adapter| OwnedObjectPath::try_from(adapter.clone()).ok())
                                .map(|adapter| adapter.to_string()),
                        );
                    }
                    _ => {}
                }
            }
        }
        Self {
            powered_by_adapter,
            adapters_with_a_connected_device,
        }
    }
}

fn flag(properties: &HashMap<String, OwnedValue>, name: &str) -> bool {
    (properties.get(name)).is_some_and(|value| bool::try_from(value).unwrap_or(false))
}

fn bluetooth(objects: &Objects) -> Bluetooth {
    let Some((_, &default_powered)) = objects.powered_by_adapter.first_key_value() else {
        return Bluetooth::NoAdapter;
    };
    let connected = (objects.powered_by_adapter.iter()).any(|(adapter, &powered)| {
        powered && objects.adapters_with_a_connected_device.contains(adapter)
    });
    match (default_powered, connected) {
        (_, true) => Bluetooth::Connected,
        (true, false) => Bluetooth::On,
        (false, false) => Bluetooth::Off,
    }
}
