// SPDX-License-Identifier: GPL-3.0-only
use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;

const NETWORK_MANAGER: &str = "org.freedesktop.NetworkManager";
const NETWORK_MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
// NetworkManager names the absent connection with the root path.
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.html (checked 2026-12-17)
const NO_CONNECTION: &str = "/";

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    #[zbus(property)]
    fn primary_connection(&self) -> zbus::Result<OwnedObjectPath>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Connected,
    Disconnected,
}

pub async fn follow(system: &Connection, report: impl Fn(Option<Network>)) {
    match network_manager(system).await {
        Ok((manager, changes)) => {
            bus::report_each_change(changes, async || network(&manager).await, report).await;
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
    let rule = SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
        .sent_by(NETWORK_MANAGER)
        .at(NETWORK_MANAGER_PATH);
    let changes = bus::changes(system, &[rule]).await?;
    let manager = NetworkManagerProxy::builder(system)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok((manager, changes))
}

async fn network(manager: &NetworkManagerProxy<'_>) -> Option<Network> {
    let primary = manager.primary_connection().await.ok()?;
    Some(if primary.as_str() == NO_CONNECTION {
        Network::Disconnected
    } else {
        Network::Connected
    })
}
