// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::NO_OBJECT;
use crate::quantity::BitsPerSecond;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{DeserializeDict, OwnedObjectPath, Type, Value};

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.IP4Config",
    default_service = "org.freedesktop.NetworkManager"
)]
trait IpConfig {
    #[zbus(property)]
    fn address_data(&self) -> zbus::Result<Vec<AddressData>>;
    #[zbus(property)]
    fn gateway(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn route_data(&self) -> zbus::Result<Vec<RouteData>>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wired",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Wired {
    #[zbus(property)]
    fn speed(&self) -> zbus::Result<u32>;
}

const IP4_CONFIG: &str = "org.freedesktop.NetworkManager.IP4Config";
const IP6_CONFIG: &str = "org.freedesktop.NetworkManager.IP6Config";

// AddressData and RouteData of org.freedesktop.NetworkManager.IP4Config (checked 2026-12-19).
// https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.IP4Config.html
#[derive(Clone, Debug, PartialEq, Eq, DeserializeDict, Type, Value)]
#[zvariant(signature = "a{sv}", crate = "zbus::zvariant")]
pub(super) struct AddressData {
    address: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, DeserializeDict, Type, Value)]
#[zvariant(signature = "a{sv}", crate = "zbus::zvariant")]
pub(super) struct RouteData {
    dest: Option<String>,
    prefix: Option<u32>,
    #[zvariant(rename = "next-hop")]
    next_hop: Option<String>,
    metric: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Addresses {
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
    pub gateway: Option<IpAddr>,
    pub routes: Vec<Route>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub destination: Destination,
    pub via: Option<IpAddr>,
    pub metric: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destination {
    pub address: IpAddr,
    pub prefix: u8,
}

impl Destination {
    #[must_use]
    pub const fn is_default(self) -> bool {
        self.prefix == 0
    }
}

pub(super) struct IpConfigs {
    pub ipv4: OwnedObjectPath,
    pub ipv6: OwnedObjectPath,
}

#[derive(Default)]
pub(super) struct IpConfigReading {
    pub addresses: Vec<AddressData>,
    pub gateway: String,
    pub routes: Vec<RouteData>,
}

pub(super) async fn read(system: &Connection, configs: IpConfigs) -> zbus::Result<Addresses> {
    let ipv4 = read_config(system, configs.ipv4, IP4_CONFIG).await?;
    let ipv6 = read_config(system, configs.ipv6, IP6_CONFIG).await?;
    Ok(addresses(&ipv4, &ipv6))
}

async fn read_config(
    system: &Connection,
    path: OwnedObjectPath,
    interface: &'static str,
) -> zbus::Result<IpConfigReading> {
    if path.as_str() == NO_OBJECT {
        return Ok(IpConfigReading::default());
    }
    let config = IpConfigProxy::builder(system)
        .path(path)?
        .interface(interface)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok(IpConfigReading {
        addresses: config.address_data().await?,
        gateway: config.gateway().await?,
        routes: config.route_data().await?,
    })
}

pub(super) fn addresses(ipv4: &IpConfigReading, ipv6: &IpConfigReading) -> Addresses {
    let ipv6_addresses: Vec<Ipv6Addr> = parsed(&ipv6.addresses).collect();
    Addresses {
        ipv4: parsed(&ipv4.addresses).next(),
        ipv6: ipv6_addresses
            .iter()
            .copied()
            .min_by_key(Ipv6Addr::is_unicast_link_local),
        gateway: [&ipv4.gateway, &ipv6.gateway]
            .into_iter()
            .find_map(|gateway| gateway.parse().ok()),
        routes: (ipv4.routes.iter().chain(&ipv6.routes))
            .filter_map(Route::from_data)
            .collect(),
    }
}

fn parsed<A: FromStr>(addresses: &[AddressData]) -> impl Iterator<Item = A> + '_ {
    (addresses.iter()).filter_map(|data| data.address.as_deref()?.parse().ok())
}

impl Route {
    fn from_data(data: &RouteData) -> Option<Self> {
        Some(Self {
            destination: Destination {
                address: data.dest.as_deref()?.parse().ok()?,
                prefix: u8::try_from(data.prefix?).ok()?,
            },
            via: (data.next_hop.as_deref()).and_then(|hop| hop.parse().ok()),
            metric: data.metric,
        })
    }
}

pub(super) async fn wired_speed(
    system: &Connection,
    device: &OwnedObjectPath,
) -> zbus::Result<Option<BitsPerSecond>> {
    let megabits = WiredProxy::builder(system)
        .path(device.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await?
        .speed()
        .await?;
    Ok((megabits > 0).then(|| BitsPerSecond::from_megabits(megabits)))
}
