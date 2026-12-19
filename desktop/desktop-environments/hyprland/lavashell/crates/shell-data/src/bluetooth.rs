// SPDX-License-Identifier: GPL-3.0-only
mod agent;
mod calls;
mod devices;
#[cfg(test)]
mod fixtures;
mod groups;
mod session;
#[cfg(test)]
mod tests;

pub use groups::DeviceGroups;

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use crate::quantity::Percent;
use async_executor::LocalExecutor;
use calls::{BluezAccess, Request};
use devices::BluezObjectsProxy;
use futures_lite::{Stream, StreamExt, stream};
use std::str::FromStr;
use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::zvariant::ObjectPath;

const BLUEZ: &str = "org.bluez";
const BLUEZ_OBJECTS: &str = "/org/bluez";
const OBJECT_MANAGER: &str = "org.freedesktop.DBus.ObjectManager";

#[derive(Clone, Debug, PartialEq)]
pub struct Bluetooth {
    pub adapters: Vec<Adapter>,
    pub prompt: Option<PairingPrompt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BluetoothSummary {
    NoAdapter,
    Off,
    On,
    Connected { device: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Adapter {
    pub id: AdapterId,
    pub name: String,
    pub powered: bool,
    pub discoverable: bool,
    pub discovering: bool,
    pub devices: Vec<Device>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: DeviceId,
    pub address: String,
    pub name: String,
    pub device_name: Option<String>,
    pub icon: Option<String>,
    pub kind: DeviceKind,
    pub state: DeviceState,
    pub paired: bool,
    pub bonded: bool,
    pub switches: DeviceSwitches,
    pub battery: Option<Percent>,
    pub failure: Option<DeviceFailure>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceSwitches {
    pub trusted: bool,
    pub wake_allowed: bool,
    pub blocked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Headphones,
    Speaker,
    Keyboard,
    Mouse,
    GameController,
    Phone,
    Computer,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceState {
    Connected,
    Connecting,
    Disconnecting,
    Pairing,
    Paired,
    Available,
}

impl DeviceState {
    #[must_use]
    pub const fn is_connected(self) -> bool {
        matches!(self, Self::Connected | Self::Disconnecting)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceFailure {
    PairingFailed,
    ConnectionFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairingPrompt {
    pub device: DeviceId,
    pub code: PairingCode,
    pub kind: PromptKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    Compare,
    Type,
}

// BlueZ passkeys and PIN codes are always six digits, zero-padded at the start.
// https://github.com/bluez/bluez/blob/master/doc/org.bluez.Agent.rst (checked 2026-12-19)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairingCode(u32);

// https://github.com/bluez/bluez/blob/master/doc/org.bluez.Agent.rst: passkeys lie
// between 0 and 999999 (checked 2026-12-19)
const LARGEST_PAIRING_CODE: u32 = 999_999;

impl PairingCode {
    #[must_use]
    pub const fn new(code: u32) -> Option<Self> {
        if code <= LARGEST_PAIRING_CODE {
            Some(Self(code))
        } else {
            None
        }
    }

    #[must_use]
    pub fn digits(self) -> String {
        format!("{:06}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AdapterId(ObjectPath<'static>);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(ObjectPath<'static>);

#[derive(Debug, thiserror::Error)]
#[error("a Bluetooth object is named by a D-Bus object path")]
pub struct NotAnObjectPath(#[source] zbus::zvariant::Error);

impl FromStr for DeviceId {
    type Err = NotAnObjectPath;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        object_path(path).map(Self)
    }
}

impl FromStr for AdapterId {
    type Err = NotAnObjectPath;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        object_path(path).map(Self)
    }
}

fn object_path(path: &str) -> Result<ObjectPath<'static>, NotAnObjectPath> {
    ObjectPath::try_from(path.to_owned()).map_err(NotAnObjectPath)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BluetoothCommand {
    SwitchAdapter {
        adapter: AdapterId,
        powered: bool,
    },
    Discoverable {
        adapter: AdapterId,
        discoverable: bool,
    },
    Scan {
        adapter: AdapterId,
    },
    Pair {
        device: DeviceId,
    },
    CancelPair {
        device: DeviceId,
    },
    ConfirmCode {
        device: DeviceId,
        confirmed: bool,
    },
    Connect {
        device: DeviceId,
    },
    Disconnect {
        device: DeviceId,
    },
    Forget {
        device: DeviceId,
    },
    Trusted {
        device: DeviceId,
        trusted: bool,
    },
    WakeAllowed {
        device: DeviceId,
        allowed: bool,
    },
    Blocked {
        device: DeviceId,
        blocked: bool,
    },
}

impl Bluetooth {
    #[must_use]
    pub fn default_adapter(&self) -> Option<&Adapter> {
        self.adapters.first()
    }

    #[must_use]
    pub fn summary(&self) -> BluetoothSummary {
        let Some(default) = self.default_adapter() else {
            return BluetoothSummary::NoAdapter;
        };
        let connected = (self.adapters.iter())
            .filter(|adapter| adapter.powered)
            .flat_map(|adapter| &adapter.devices)
            .find(|device| device.state.is_connected());
        match (connected, default.powered) {
            (Some(device), _) => BluetoothSummary::Connected {
                device: device.name.clone(),
            },
            (None, true) => BluetoothSummary::On,
            (None, false) => BluetoothSummary::Off,
        }
    }
}

pub async fn follow(
    system: &Connection,
    commands: impl Stream<Item = BluetoothCommand>,
    report: impl Fn(Option<Bluetooth>),
) {
    match bluez(system).await {
        Ok((objects, changes, owners)) => {
            let executor = LocalExecutor::new();
            let (finished, finishings) = async_channel::unbounded();
            let (agent_requests, prompts) = async_channel::unbounded();
            if let Err(failure) = agent::serve(system, agent_requests).await {
                log::warn!("the Bluetooth pairing agent cannot be served: {failure}");
            }
            let access = BluezAccess::new(system, objects, &executor, finished);
            access.register_agent().await;
            let requests = stream::or(
                stream::or(commands.map(Request::Command), owners),
                stream::or(
                    prompts.map(Request::Agent),
                    finishings.map(Request::Finished),
                ),
            );
            let read = async || access.bluetooth().await;
            let obey = async |_: &Option<Bluetooth>, request| access.obey(request).await;
            executor
                .run(bus::serve(changes, requests, read, obey, report))
                .await;
        }
        Err(failure) => {
            log::warn!("bluetooth cannot be followed: {failure}");
            report(None);
        }
    }
}

async fn bluez(
    system: &Connection,
) -> zbus::Result<(
    BluezObjectsProxy<'static>,
    Changes,
    impl Stream<Item = Request>,
)> {
    let rules = [
        SignalRule::new(OBJECT_MANAGER, "InterfacesAdded").sent_by(BLUEZ),
        SignalRule::new(OBJECT_MANAGER, "InterfacesRemoved").sent_by(BLUEZ),
        SignalRule::new(PROPERTIES, PROPERTIES_CHANGED)
            .sent_by(BLUEZ)
            .under(BLUEZ_OBJECTS),
    ];
    let changes = bus::changes(system, &rules).await?;
    let objects = BluezObjectsProxy::new(system).await?;
    let owners = (DBusProxy::new(system).await?)
        .receive_name_owner_changed_with_args(&[(0, BLUEZ)])
        .await?
        .filter_map(|change| {
            let arguments = (change.args())
                .inspect_err(|failure| log::warn!("a BlueZ owner change cannot be read: {failure}"))
                .ok()?;
            Some(if arguments.new_owner().is_some() {
                Request::BluezStarted
            } else {
                Request::BluezStopped
            })
        });
    Ok((objects, changes, owners))
}
