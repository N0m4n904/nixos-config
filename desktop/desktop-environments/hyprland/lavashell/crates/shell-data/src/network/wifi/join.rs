// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::super::NetworkManagerProxy;
use super::super::device::{self, DeviceState, StateChangedStream};
use super::{access_points, compare_signals, saved, wireless};
use async_channel::Receiver;
use futures_lite::{StreamExt, future};
use std::fmt;
use zbus::Connection;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, SerializeDict, Type};

// IEEE 802.11-2020, J.4.1: a WPA passphrase holds 8 to 63 characters (checked 2026-12-19).
const SHORTEST_PASSPHRASE: usize = 8;
// NMDeviceStateReason in nm-dbus-interface.h of NetworkManager 1.58.1 (checked 2026-12-19).
// https://networkmanager.dev/docs/api/latest/nm-dbus-types.html
const REASON_NO_SECRETS: u32 = 7;
// NetworkManager picks the access point itself when given the root path.
const ANY_ACCESS_POINT: ObjectPath<'static> = ObjectPath::from_static_str_unchecked("/");

#[derive(Clone, PartialEq, Eq)]
pub struct Passphrase(String);

impl Passphrase {
    #[must_use]
    pub fn new(text: String) -> Option<Self> {
        Self::long_enough(text.chars().count()).then_some(Self(text))
    }

    #[must_use]
    pub const fn long_enough(characters: usize) -> bool {
        characters >= SHORTEST_PASSPHRASE
    }
}

impl fmt::Debug for Passphrase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Passphrase(..)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinRequest {
    pub interface: String,
    pub network: String,
    pub passphrase: Option<Passphrase>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinAttempt {
    pub interface: String,
    pub network: String,
    pub outcome: JoinOutcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinOutcome {
    Pending,
    Joined,
    Failed(JoinFailure),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinFailure {
    PasswordRejected,
    ConnectionFailed,
}

impl JoinFailure {
    const fn from_reason(reason: u32) -> Self {
        match reason {
            REASON_NO_SECRETS => Self::PasswordRejected,
            _ => Self::ConnectionFailed,
        }
    }
}

// NetworkManager completes the rest of the connection from the access point.
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.html#gdbus-method-org-freedesktop-NetworkManager.AddAndActivateConnection
#[derive(SerializeDict, Type)]
#[zvariant(signature = "a{sa{sv}}", crate = "zbus::zvariant")]
pub(in crate::network) struct NewConnection {
    #[zvariant(rename = "802-11-wireless-security")]
    security: Option<WirelessSecurity>,
}

#[derive(SerializeDict, Type)]
#[zvariant(signature = "a{sv}", crate = "zbus::zvariant")]
struct WirelessSecurity {
    psk: String,
}

impl NewConnection {
    fn protected_by(passphrase: Option<Passphrase>) -> Self {
        Self {
            security: passphrase.map(|Passphrase(psk)| WirelessSecurity { psk }),
        }
    }
}

pub(in crate::network) async fn follow(
    system: &Connection,
    manager: &NetworkManagerProxy<'_>,
    requests: Receiver<JoinRequest>,
    report: impl Fn(JoinAttempt),
) {
    let mut next = requests.recv().await.ok();
    while let Some(request) = next {
        let joining = async {
            attempt(system, manager, request, &report).await;
            future::pending().await
        };
        next = future::or(joining, async { requests.recv().await.ok() }).await;
    }
}

async fn attempt(
    system: &Connection,
    manager: &NetworkManagerProxy<'_>,
    request: JoinRequest,
    report: &impl Fn(JoinAttempt),
) {
    let (interface, network) = (request.interface.clone(), request.network.clone());
    let reported = |outcome| {
        report(JoinAttempt {
            interface: interface.clone(),
            network: network.clone(),
            outcome,
        });
    };
    reported(JoinOutcome::Pending);
    let outcome = join(system, manager, request)
        .await
        .unwrap_or_else(|failure| {
            log::warn!("the Wi-Fi network {network} cannot be joined: {failure}");
            JoinOutcome::Failed(JoinFailure::ConnectionFailed)
        });
    reported(outcome);
}

async fn join(
    system: &Connection,
    manager: &NetworkManagerProxy<'_>,
    request: JoinRequest,
) -> zbus::Result<JoinOutcome> {
    let path = manager.get_device_by_ip_iface(&request.interface).await?;
    let device = device::proxy(system, path.clone()).await?;
    let mut changes = device.receive_state_transition().await?;
    let ssid = request.network.as_bytes();
    let wireless = wireless(system, &path).await?;
    let point = (access_points(system, &wireless).await?.into_iter())
        .filter(|point| point.ssid == ssid)
        .max_by(|one, other| compare_signals(one.signal, other.signal))
        .map_or_else(|| ANY_ACCESS_POINT.into(), |point| point.path);
    let saved = (saved::read(system, device.available_connections().await?)
        .await?
        .into_iter())
    .find(|connection| connection.ssid == ssid);
    let added = match (saved, request.passphrase) {
        (Some(saved), None) => {
            let active = manager
                .activate_connection(&saved.path, &path, &point)
                .await?;
            log::debug!(
                "{} joins through the saved connection {active}",
                request.network
            );
            None
        }
        (_, passphrase) => {
            let (connection, active) = manager
                .add_and_activate_connection(
                    &NewConnection::protected_by(passphrase),
                    &path,
                    &point,
                )
                .await?;
            log::debug!(
                "{} joins through the new connection {active}",
                request.network
            );
            Some(connection)
        }
    };
    let outcome = settled(&mut changes).await;
    if let (JoinOutcome::Failed(_), Some(connection)) = (outcome, added) {
        forget(system, connection).await;
    }
    Ok(outcome)
}

async fn settled(changes: &mut StateChangedStream) -> JoinOutcome {
    while let Some(change) = changes.next().await {
        match change.args() {
            Ok(change) => match DeviceState::from_wire(*change.new_state()) {
                DeviceState::Activated => return JoinOutcome::Joined,
                DeviceState::Failed => {
                    return JoinOutcome::Failed(JoinFailure::from_reason(*change.reason()));
                }
                DeviceState::Unmanaged | DeviceState::Other => {}
            },
            Err(failure) => log::warn!("a device state change cannot be read: {failure}"),
        }
    }
    JoinOutcome::Failed(JoinFailure::ConnectionFailed)
}

async fn forget(system: &Connection, connection: OwnedObjectPath) {
    if let Err(failure) = saved::delete(system, connection.clone()).await {
        log::warn!("the failed connection {connection} cannot be removed: {failure}");
    }
}
