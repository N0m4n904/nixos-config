// SPDX-License-Identifier: GPL-3.0-only
use super::{BLUEZ, DeviceId, PairingCode};
use async_channel::Sender;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::names::WellKnownName;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};
use zbus::{Connection, DBusError};

// https://github.com/bluez/bluez/blob/master/doc/org.bluez.Agent.rst and
// org.bluez.AgentManager.rst (checked 2026-12-19)
const AGENT_PATH: ObjectPath<'static> =
    ObjectPath::from_static_str_unchecked("/hyprland/shell/bluetooth_agent");
const KEYBOARD_DISPLAY: &str = "KeyboardDisplay";

#[zbus::proxy(
    interface = "org.bluez.AgentManager1",
    default_service = "org.bluez",
    default_path = "/org/bluez"
)]
trait AgentManager {
    fn register_agent(&self, agent: &ObjectPath<'_>, capability: &str) -> zbus::Result<()>;
    fn request_default_agent(&self, agent: &ObjectPath<'_>) -> zbus::Result<()>;
}

pub(super) enum AgentRequest {
    Confirm {
        device: DeviceId,
        code: PairingCode,
        answer: Sender<bool>,
    },
    Display {
        device: DeviceId,
        code: PairingCode,
    },
    Authorize {
        device: DeviceId,
        answer: Sender<bool>,
    },
    Dismiss,
}

#[derive(Debug, DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum AgentRefusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected,
}

impl From<zbus::fdo::Error> for AgentRefusal {
    fn from(failure: zbus::fdo::Error) -> Self {
        Self::ZBus(failure.into())
    }
}

struct PairingAgent {
    requests: Sender<AgentRequest>,
}

pub(super) async fn serve(system: &Connection, requests: Sender<AgentRequest>) -> zbus::Result<()> {
    let added = (system.object_server())
        .at(&AGENT_PATH, PairingAgent { requests })
        .await?;
    if !added {
        log::warn!("another Bluetooth pairing agent is already served by the shell");
    }
    Ok(())
}

pub(super) async fn register(system: &Connection) -> zbus::Result<()> {
    let manager = AgentManagerProxy::new(system).await?;
    manager
        .register_agent(&AGENT_PATH, KEYBOARD_DISPLAY)
        .await?;
    manager.request_default_agent(&AGENT_PATH).await
}

#[zbus::interface(name = "org.bluez.Agent1")]
impl PairingAgent {
    async fn release(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        self.forward(AgentRequest::Dismiss).await
    }

    async fn request_pin_code(
        &self,
        device: OwnedObjectPath,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<String, AgentRefusal> {
        from_bluez(connection, &header).await?;
        log::info!("{device} asks for a PIN code to be typed, which the shell does not offer");
        Err(AgentRefusal::Rejected)
    }

    async fn display_pin_code(
        &self,
        device: OwnedObjectPath,
        pincode: String,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        let code = (pincode.parse().ok().and_then(PairingCode::new)).ok_or_else(|| {
            log::warn!("the PIN code {pincode:?} for {device} is not six digits");
            AgentRefusal::Rejected
        })?;
        self.forward(AgentRequest::Display {
            device: DeviceId(device.into_inner()),
            code,
        })
        .await
    }

    async fn request_passkey(
        &self,
        device: OwnedObjectPath,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<u32, AgentRefusal> {
        from_bluez(connection, &header).await?;
        log::info!("{device} asks for a passkey to be typed, which the shell does not offer");
        Err(AgentRefusal::Rejected)
    }

    async fn display_passkey(
        &self,
        device: OwnedObjectPath,
        passkey: u32,
        entered: u16,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        log::debug!("{entered} digits of the passkey are typed on {device}");
        self.forward(AgentRequest::Display {
            code: passkey_code(&device, passkey)?,
            device: DeviceId(device.into_inner()),
        })
        .await
    }

    async fn request_confirmation(
        &self,
        device: OwnedObjectPath,
        passkey: u32,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        let (answer, answered) = async_channel::bounded(1);
        self.forward(AgentRequest::Confirm {
            code: passkey_code(&device, passkey)?,
            device: DeviceId(device.into_inner()),
            answer,
        })
        .await?;
        accepted(answered.recv().await.unwrap_or(false))
    }

    async fn request_authorization(
        &self,
        device: OwnedObjectPath,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        self.authorize(device).await
    }

    async fn authorize_service(
        &self,
        device: OwnedObjectPath,
        uuid: String,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        log::debug!("{device} asks to use the service {uuid}");
        self.authorize(device).await
    }

    async fn cancel(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(), AgentRefusal> {
        from_bluez(connection, &header).await?;
        self.forward(AgentRequest::Dismiss).await
    }
}

impl PairingAgent {
    async fn forward(&self, request: AgentRequest) -> Result<(), AgentRefusal> {
        self.requests.send(request).await.map_err(|failure| {
            log::warn!("the Bluetooth pairing agent is no longer heard: {failure}");
            AgentRefusal::Rejected
        })
    }

    async fn authorize(&self, device: OwnedObjectPath) -> Result<(), AgentRefusal> {
        let (answer, answered) = async_channel::bounded(1);
        self.forward(AgentRequest::Authorize {
            device: DeviceId(device.into_inner()),
            answer,
        })
        .await?;
        accepted(answered.recv().await.unwrap_or(false))
    }
}

fn passkey_code(device: &OwnedObjectPath, passkey: u32) -> Result<PairingCode, AgentRefusal> {
    PairingCode::new(passkey).ok_or_else(|| {
        log::warn!("the passkey {passkey} for {device} is longer than six digits");
        AgentRefusal::Rejected
    })
}

fn accepted(answer: bool) -> Result<(), AgentRefusal> {
    if answer {
        Ok(())
    } else {
        Err(AgentRefusal::Rejected)
    }
}

async fn from_bluez(connection: &Connection, header: &Header<'_>) -> Result<(), AgentRefusal> {
    let bluez = DBusProxy::new(connection)
        .await?
        .get_name_owner(WellKnownName::from_static_str_unchecked(BLUEZ).into())
        .await?;
    if header.sender() == Some(&bluez.as_ref()) {
        Ok(())
    } else {
        log::warn!(
            "a Bluetooth pairing request from {:?} is not from BlueZ",
            header.sender()
        );
        Err(AgentRefusal::Rejected)
    }
}
