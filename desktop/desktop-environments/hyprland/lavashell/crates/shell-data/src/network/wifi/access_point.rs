// SPDX-License-Identifier: GPL-3.0-only
use super::{WifiBand, WifiGeneration, WifiSecurity};
use crate::quantity::{BitsPerSecond, Percent};
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedObjectPath;

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.AccessPoint",
    default_service = "org.freedesktop.NetworkManager"
)]
trait AccessPoint {
    #[zbus(property)]
    fn ssid(&self) -> zbus::Result<Vec<u8>>;
    #[zbus(property)]
    fn strength(&self) -> zbus::Result<u8>;
    #[zbus(property)]
    fn frequency(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn max_bitrate(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn flags(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn wpa_flags(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn rsn_flags(&self) -> zbus::Result<u32>;
}

// NM80211ApFlags and NM80211ApSecurityFlags of NetworkManager 1.58.1 (checked 2026-12-19).
// https://networkmanager.dev/docs/api/latest/nm-dbus-types.html
const PRIVACY: u32 = 0x1;
const KEY_MANAGEMENT_PSK: u32 = 0x100;
const KEY_MANAGEMENT_802_1X: u32 = 0x200;
const KEY_MANAGEMENT_SAE: u32 = 0x400;
const KEY_MANAGEMENT_EAP_SUITE_B_192: u32 = 0x2000;

// Channel numbering of IEEE 802.11-2020, Annex E (checked 2026-12-19).
const BAND_2_4_GHZ: std::ops::Range<u32> = 2400..2500;
const BAND_5_GHZ: std::ops::Range<u32> = 5150..5900;
const BAND_6_GHZ: std::ops::Range<u32> = 5925..7125;
const CHANNEL_SPACING_MEGAHERTZ: u32 = 5;
const CHANNEL_14: u32 = 14;
const CHANNEL_14_MEGAHERTZ: u32 = 2484;
const CHANNEL_0_MEGAHERTZ_2_4_GHZ: u32 = 2407;
const CHANNEL_0_MEGAHERTZ_5_GHZ: u32 = 5000;
const CHANNEL_0_MEGAHERTZ_6_GHZ: u32 = 5950;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AccessPointReading {
    pub path: OwnedObjectPath,
    pub ssid: Vec<u8>,
    pub signal: Option<Percent>,
    pub frequency: u32,
    pub bssid: String,
    pub max_bitrate: BitsPerSecond,
    pub security: WifiSecurity,
}

pub(super) async fn read(
    system: &Connection,
    path: OwnedObjectPath,
) -> zbus::Result<AccessPointReading> {
    let point = AccessPointProxy::builder(system)
        .path(path.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let strength = point.strength().await?;
    Ok(AccessPointReading {
        path,
        ssid: point.ssid().await?,
        signal: Percent::new(f64::from(strength)),
        frequency: point.frequency().await?,
        bssid: point.hw_address().await?,
        max_bitrate: BitsPerSecond::from_kilobits(point.max_bitrate().await?),
        security: WifiSecurity::from_flags(
            point.flags().await?,
            point.wpa_flags().await?,
            point.rsn_flags().await?,
        ),
    })
}

impl WifiSecurity {
    pub(super) const fn from_flags(flags: u32, wpa: u32, rsn: u32) -> Self {
        let keys = wpa | rsn;
        if keys & (KEY_MANAGEMENT_802_1X | KEY_MANAGEMENT_EAP_SUITE_B_192) != 0 {
            Self::Enterprise
        } else if rsn & KEY_MANAGEMENT_SAE != 0 {
            Self::Wpa3
        } else if rsn & KEY_MANAGEMENT_PSK != 0 {
            Self::Wpa2
        } else if wpa & KEY_MANAGEMENT_PSK != 0 {
            Self::Wpa
        } else if flags & PRIVACY != 0 && keys == 0 {
            Self::Wep
        } else {
            Self::Open
        }
    }
}

impl WifiBand {
    pub(super) fn of(frequency: u32) -> Option<Self> {
        [Self::TwoPointFour, Self::Five, Self::Six]
            .into_iter()
            .find(|band| band.megahertz().contains(&frequency))
    }

    const fn megahertz(self) -> std::ops::Range<u32> {
        match self {
            Self::TwoPointFour => BAND_2_4_GHZ,
            Self::Five => BAND_5_GHZ,
            Self::Six => BAND_6_GHZ,
        }
    }

    pub(super) const fn channel(self, frequency: u32) -> u32 {
        let channel_0_megahertz = match self {
            Self::TwoPointFour if frequency == CHANNEL_14_MEGAHERTZ => return CHANNEL_14,
            Self::TwoPointFour => CHANNEL_0_MEGAHERTZ_2_4_GHZ,
            Self::Five => CHANNEL_0_MEGAHERTZ_5_GHZ,
            Self::Six => CHANNEL_0_MEGAHERTZ_6_GHZ,
        };
        frequency.saturating_sub(channel_0_megahertz) / CHANNEL_SPACING_MEGAHERTZ
    }
}

impl WifiGeneration {
    // Carried over from the quickshell network panel, which guessed the generation from the
    // band and the fastest rate an access point offers; NetworkManager does not report it.
    pub(super) fn guessed(band: WifiBand, max_bitrate: BitsPerSecond) -> Option<Self> {
        let faster_than = |megabits| max_bitrate > BitsPerSecond::from_megabits(megabits);
        match band {
            WifiBand::Six if faster_than(2000) => Some(Self::Seven),
            WifiBand::Six => Some(Self::SixE),
            WifiBand::Five if faster_than(1000) => Some(Self::Six),
            WifiBand::Five if faster_than(400) => Some(Self::Five),
            WifiBand::Five => Some(Self::Four),
            WifiBand::TwoPointFour if faster_than(400) => Some(Self::Six),
            WifiBand::TwoPointFour if faster_than(54) => Some(Self::Four),
            WifiBand::TwoPointFour => None,
        }
    }
}
