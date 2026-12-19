// SPDX-License-Identifier: GPL-3.0-only
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{DeserializeDict, OwnedObjectPath, Type};

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager"
)]
trait SettingsConnection {
    fn get_settings(&self) -> zbus::Result<ConnectionSettings>;
    fn delete(&self) -> zbus::Result<()>;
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
