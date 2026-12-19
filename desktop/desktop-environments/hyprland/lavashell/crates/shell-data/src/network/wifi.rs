// SPDX-License-Identifier: GPL-3.0-only
mod access_point;
mod join;
mod saved;
#[cfg(test)]
mod tests;

pub use join::{JoinAttempt, JoinFailure, JoinOutcome, JoinRequest, Passphrase};
pub(super) use join::{NewConnection, follow as follow_joins};

use super::NetworkManagerProxy;
use crate::quantity::{BitsPerSecond, Percent};
use access_point::AccessPointReading;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{OwnedObjectPath, Value};

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wireless",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Wireless {
    fn request_scan(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<()>;
    #[zbus(property)]
    fn access_points(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    #[zbus(property)]
    fn active_access_point(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn last_scan(&self) -> zbus::Result<i64>;
    #[zbus(property)]
    fn bitrate(&self) -> zbus::Result<u32>;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WifiNetworks {
    pub nearby: Vec<WifiNetwork>,
    pub joined: Option<WifiNetwork>,
    pub scanning: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WifiNetwork {
    pub name: String,
    pub bssid: String,
    pub signal: Option<Percent>,
    pub band: Option<WifiBand>,
    pub channel: Option<u32>,
    pub generation: Option<WifiGeneration>,
    pub security: WifiSecurity,
    pub saved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WifiSecurity {
    Open,
    Wep,
    Wpa,
    Wpa2,
    Wpa3,
    Enterprise,
}

impl WifiSecurity {
    #[must_use]
    pub const fn needs_passphrase(self) -> bool {
        !matches!(self, Self::Open)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WifiBand {
    TwoPointFour,
    Five,
    Six,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WifiGeneration {
    Four,
    Five,
    Six,
    SixE,
    Seven,
}

#[derive(Default)]
pub(super) struct PendingScans(RefCell<BTreeMap<String, i64>>);

impl PendingScans {
    fn scanning(&self, interface: &str, last_scan: i64) -> bool {
        let mut pending = self.0.borrow_mut();
        pending.retain(|scanned, before| scanned != interface || *before == last_scan);
        pending.contains_key(interface)
    }
}

pub(super) struct WifiReading {
    pub networks: WifiNetworks,
    pub speed: Option<BitsPerSecond>,
}

pub(super) async fn read(
    system: &Connection,
    device: &OwnedObjectPath,
    interface: &str,
    available: Vec<OwnedObjectPath>,
    scans: &PendingScans,
) -> zbus::Result<WifiReading> {
    let wireless = wireless(system, device).await?;
    let active = wireless.active_access_point().await?;
    let saved: Vec<Vec<u8>> = (saved::read(system, available).await?.into_iter())
        .map(|connection| connection.ssid)
        .collect();
    let points = access_points(system, &wireless).await?;
    let bitrate = wireless.bitrate().await?;
    Ok(WifiReading {
        networks: WifiNetworks {
            joined: (points.iter())
                .find(|point| point.path == active)
                .and_then(|point| network(point, &saved)),
            nearby: nearby(&points, &saved),
            scanning: scans.scanning(interface, wireless.last_scan().await?),
        },
        speed: (bitrate > 0).then(|| BitsPerSecond::from_kilobits(bitrate)),
    })
}

pub(super) async fn scan(
    system: &Connection,
    manager: &NetworkManagerProxy<'_>,
    interface: String,
    scans: &PendingScans,
) -> zbus::Result<()> {
    let device = manager.get_device_by_ip_iface(&interface).await?;
    let wireless = wireless(system, &device).await?;
    let before = wireless.last_scan().await?;
    wireless.request_scan(HashMap::new()).await?;
    scans.0.borrow_mut().extend([(interface, before)]);
    Ok(())
}

async fn wireless(
    system: &Connection,
    device: &OwnedObjectPath,
) -> zbus::Result<WirelessProxy<'static>> {
    WirelessProxy::builder(system)
        .path(device.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn access_points(
    system: &Connection,
    wireless: &WirelessProxy<'_>,
) -> zbus::Result<Vec<AccessPointReading>> {
    let mut points = Vec::new();
    for path in wireless.access_points().await? {
        match access_point::read(system, path.clone()).await {
            Ok(point) => points.push(point),
            Err(failure) => log::debug!("the access point {path} cannot be read: {failure}"),
        }
    }
    Ok(points)
}

fn network(point: &AccessPointReading, saved: &[Vec<u8>]) -> Option<WifiNetwork> {
    let name = String::from_utf8(point.ssid.clone()).ok()?;
    if name.is_empty() {
        return None;
    }
    let band = WifiBand::of(point.frequency);
    Some(WifiNetwork {
        name,
        bssid: point.bssid.clone(),
        signal: point.signal,
        band,
        channel: band.map(|band| band.channel(point.frequency)),
        generation: band.and_then(|band| WifiGeneration::guessed(band, point.max_bitrate)),
        security: point.security,
        saved: saved.contains(&point.ssid),
    })
}

fn nearby(points: &[AccessPointReading], saved: &[Vec<u8>]) -> Vec<WifiNetwork> {
    let mut networks: Vec<WifiNetwork> = (points.iter())
        .filter_map(|point| network(point, saved))
        .collect();
    networks.sort_by(strongest_first);
    let mut named = BTreeSet::new();
    networks.retain(|network| named.insert(network.name.clone()));
    networks
}

fn strongest_first(one: &WifiNetwork, other: &WifiNetwork) -> Ordering {
    compare_signals(other.signal, one.signal)
        .then_with(|| one.name.cmp(&other.name))
        .then_with(|| one.bssid.cmp(&other.bssid))
}

fn compare_signals(one: Option<Percent>, other: Option<Percent>) -> Ordering {
    one.partial_cmp(&other).unwrap_or(Ordering::Equal)
}
