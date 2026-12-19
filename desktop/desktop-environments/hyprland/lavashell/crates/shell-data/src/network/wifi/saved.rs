// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::serialized::Context;
use zbus::zvariant::{self, DeserializeDict, LE, OwnedObjectPath, OwnedValue, Type, to_bytes};

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager"
)]
trait SettingsConnection {
    fn get_settings(&self) -> zbus::Result<ConnectionSettings>;
    #[zbus(name = "GetSettings")]
    fn get_stored_settings(&self) -> zbus::Result<StoredSettings>;
    fn update(&self, settings: &StoredSettings) -> zbus::Result<()>;
    fn delete(&self) -> zbus::Result<()>;
}

// Update replaces every setting of the connection, so the stored ones travel back along.
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.Settings.Connection.html (checked 2026-12-19)
#[derive(Debug, PartialEq, Deserialize, Serialize, Type)]
struct StoredSettings(HashMap<String, HashMap<String, OwnedValue>>);

impl StoredSettings {
    fn of<T: Serialize + Type>(settings: &T) -> zvariant::Result<Self> {
        let sent = to_bytes(Context::new_dbus(LE, 0), settings)?;
        sent.deserialize().map(|(stored, _)| stored)
    }

    fn overridden_by(mut self, newer: Self) -> Self {
        for (section, entries) in newer.0 {
            self.0.entry(section).or_default().extend(entries);
        }
        self
    }
}

// The 802-11-wireless setting of a NetworkManager connection (checked 2026-12-19).
// https://networkmanager.dev/docs/api/latest/settings-802-11-wireless.html
#[derive(Clone, Debug, PartialEq, Eq, DeserializeDict, Type)]
#[zvariant(signature = "a{sa{sv}}", crate = "zbus::zvariant")]
struct ConnectionSettings {
    #[zvariant(rename = "802-11-wireless")]
    wireless: Option<WirelessSettings>,
}

#[derive(Clone, Debug, PartialEq, Eq, DeserializeDict, Type)]
#[zvariant(signature = "a{sv}", crate = "zbus::zvariant")]
struct WirelessSettings {
    ssid: Option<Vec<u8>>,
}

pub(super) struct SavedConnection {
    pub path: OwnedObjectPath,
    pub ssid: Vec<u8>,
}

pub(super) async fn read(
    system: &Connection,
    available: Vec<OwnedObjectPath>,
) -> zbus::Result<Vec<SavedConnection>> {
    let mut saved = Vec::new();
    for path in available {
        let settings = settings_connection(system, path.clone())
            .await?
            .get_settings()
            .await?;
        let ssid = settings.wireless.and_then(|wireless| wireless.ssid);
        saved.extend(ssid.map(|ssid| SavedConnection { path, ssid }));
    }
    Ok(saved)
}

pub(super) async fn store<T: Serialize + Type>(
    system: &Connection,
    path: OwnedObjectPath,
    settings: &T,
) -> zbus::Result<()> {
    let newer = StoredSettings::of(settings)?;
    let connection = settings_connection(system, path).await?;
    let stored = connection.get_stored_settings().await?;
    connection.update(&stored.overridden_by(newer)).await
}

pub(super) async fn delete(system: &Connection, path: OwnedObjectPath) -> zbus::Result<()> {
    settings_connection(system, path).await?.delete().await
}

async fn settings_connection(
    system: &Connection,
    path: OwnedObjectPath,
) -> zbus::Result<SettingsConnectionProxy<'static>> {
    SettingsConnectionProxy::builder(system)
        .path(path)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}
