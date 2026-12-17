// SPDX-License-Identifier: GPL-3.0-only
use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use crate::quantity::Percent;
use zbus::Connection;
use zbus::proxy::CacheProperties;

const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY_DEVICE: &str = "/org/freedesktop/UPower/devices/DisplayDevice";

#[zbus::proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower/devices/DisplayDevice"
)]
trait Device {
    #[zbus(property, name = "Type")]
    fn kind(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn is_present(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn percentage(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub level: Percent,
    pub state: BatteryState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Empty,
    FullyCharged,
    PendingCharge,
    PendingDischarge,
    Unknown,
}

impl BatteryState {
    #[must_use]
    pub const fn on_power(self) -> bool {
        matches!(self, Self::Charging | Self::FullyCharged)
    }

    // https://upower.freedesktop.org/docs/Device.html#Device:State (checked 2026-12-17)
    fn from_upower(state: u32) -> Self {
        match state {
            1 => Self::Charging,
            2 => Self::Discharging,
            3 => Self::Empty,
            4 => Self::FullyCharged,
            5 => Self::PendingCharge,
            6 => Self::PendingDischarge,
            _ => Self::Unknown,
        }
    }
}

// https://upower.freedesktop.org/docs/Device.html#Device:Type (checked 2026-12-17)
const BATTERY_KIND: u32 = 2;

pub async fn follow(system: &Connection, report: impl Fn(Option<Battery>)) {
    match display_device(system).await {
        Ok((device, changes)) => {
            bus::report_each_change(changes, async || battery(&device).await, report).await;
        }
        Err(failure) => {
            log::warn!("the battery cannot be followed: {failure}");
            report(None);
        }
    }
}

async fn display_device(system: &Connection) -> zbus::Result<(DeviceProxy<'static>, Changes)> {
    let rule = SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
        .sent_by(UPOWER)
        .at(DISPLAY_DEVICE);
    let changes = bus::changes(system, &[rule]).await?;
    let device = DeviceProxy::builder(system)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    Ok((device, changes))
}

async fn battery(device: &DeviceProxy<'_>) -> Option<Battery> {
    let present = device.kind().await.ok()? == BATTERY_KIND && device.is_present().await.ok()?;
    if !present {
        return None;
    }
    Some(Battery {
        level: Percent::new(device.percentage().await.ok()?)?,
        state: BatteryState::from_upower(device.state().await.ok()?),
    })
}
