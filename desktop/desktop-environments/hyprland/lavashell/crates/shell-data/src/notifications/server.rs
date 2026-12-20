// SPDX-License-Identifier: GPL-3.0-only
use super::arrivals::{ArrivalAnnouncer, NotificationArrival};
use super::markup::text_runs;
use super::open::{Announcement, Arrival, ClosedBecause};
use super::{NotificationContent, NotificationId, Urgency};
use crate::apps::AppIcon;
use async_channel::{Receiver, Sender};
use std::collections::HashMap;
use std::fmt::Display;
use std::num::NonZeroU32;
use std::time::Duration;
use url::Url;
use zbus::fdo::{self, RequestNameFlags};
use zbus::object_server::{InterfaceRef, SignalEmitter};
use zbus::zvariant::OwnedValue;
use zbus::{Connection, interface};

// https://specifications.freedesktop.org/notification-spec/1.2/protocol.html (checked 2026-12-19)
pub const NAME: &str = "org.freedesktop.Notifications";
pub const PATH: &str = "/org/freedesktop/Notifications";
const SPEC_VERSION: &str = "1.2";
const SERVER_NAME: &str = "hyprland-shell";
const VENDOR: &str = "lavashell";
const DEFAULT_ACTION: &str = "default";
const URGENCY_HINT: &str = "urgency";
const FILE_SCHEME: &str = "file";
const CAPABILITIES: [&str; 3] = ["actions", "body", "body-markup"];

// Product choice: a card the app wants shown forever (0) or for the server's time (-1) stays this long.
const LASTS_WHEN_UNSET: Duration = Duration::from_secs(6);

pub enum Request {
    Notify {
        arrival: Arrival,
        reply: Sender<NotificationId>,
    },
    Close(NotificationId),
}

pub struct ServedName {
    server: InterfaceRef<NotificationServer>,
    arrivals: InterfaceRef<ArrivalAnnouncer>,
}

pub async fn serve(session: &Connection) -> zbus::Result<(ServedName, Receiver<Request>)> {
    let (requests, received) = async_channel::unbounded();
    let server = session.object_server();
    let notification_server = NotificationServer {
        requests,
        capabilities: &CAPABILITIES,
        information: INFORMATION,
    };
    let placed = server.at(PATH, notification_server).await?;
    let announcer_placed = server.at(PATH, ArrivalAnnouncer).await?;
    let owned = session
        .request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into())
        .await?;
    log::debug!(
        "the notification server ({placed}) and its arrival announcer ({announcer_placed}) were placed, and the name is owned ({owned:?})"
    );
    let name = ServedName {
        server: server.interface(PATH).await?,
        arrivals: server.interface(PATH).await?,
    };
    Ok((name, received))
}

impl ServedName {
    pub async fn announce_arrival(&self, arrival: &NotificationArrival) -> zbus::Result<()> {
        ArrivalAnnouncer::announce(self.arrivals.signal_emitter(), arrival).await
    }

    pub async fn announce(&self, announcement: Announcement) -> zbus::Result<()> {
        let emitter = self.server.signal_emitter();
        match announcement {
            Announcement::Closed(id, because) => {
                NotificationServer::notification_closed(emitter, id.0.get(), reason(because)).await
            }
            Announcement::DefaultActionInvoked(id) => {
                NotificationServer::action_invoked(emitter, id.0.get(), DEFAULT_ACTION).await
            }
        }
    }
}

const fn reason(because: ClosedBecause) -> u32 {
    match because {
        ClosedBecause::Expired => 1,
        ClosedBecause::Dismissed => 2,
        ClosedBecause::ClosedByApp => 3,
    }
}

type ServerInformation = (&'static str, &'static str, &'static str, &'static str);

const INFORMATION: ServerInformation =
    (SERVER_NAME, VENDOR, env!("CARGO_PKG_VERSION"), SPEC_VERSION);

struct NotificationServer {
    requests: Sender<Request>,
    capabilities: &'static [&'static str],
    information: ServerInformation,
}

#[interface(name = "org.freedesktop.Notifications")]
impl NotificationServer {
    fn get_capabilities(&self) -> &'static [&'static str] {
        self.capabilities
    }

    #[zbus(out_args("name", "vendor", "version", "spec_version"))]
    fn get_server_information(&self) -> ServerInformation {
        self.information
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the notification specification fixes the arguments of Notify"
    )]
    async fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: &str,
        summary: String,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> fdo::Result<u32> {
        let arrival = Arrival {
            replaces: NonZeroU32::new(replaces_id).map(NotificationId),
            content: NotificationContent {
                app_name,
                app_icon: icon_of(app_icon),
                summary,
                body: text_runs(body),
                urgency: urgency(&hints),
                has_default_action: (actions.iter().step_by(2)).any(|key| key == DEFAULT_ACTION),
            },
            lasts: lasting(expire_timeout),
        };
        let (reply, replied) = async_channel::bounded(1);
        (self.requests.send(Request::Notify { arrival, reply }).await).map_err(stopped)?;
        let id = replied.recv().await.map_err(stopped)?;
        Ok(id.0.get())
    }

    async fn close_notification(&self, id: u32) -> fdo::Result<()> {
        let Some(id) = NonZeroU32::new(id) else {
            return Ok(());
        };
        (self.requests.send(Request::Close(NotificationId(id))).await).map_err(stopped)
    }

    #[zbus(signal)]
    async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;
}

fn urgency(hints: &HashMap<String, OwnedValue>) -> Urgency {
    match hints.get(URGENCY_HINT).map(u8::try_from) {
        Some(Ok(0)) => Urgency::Low,
        Some(Ok(2)) => Urgency::Critical,
        _ => Urgency::Normal,
    }
}

pub fn icon_of(app_icon: &str) -> Option<AppIcon> {
    if app_icon.is_empty() {
        return None;
    }
    let file = (Url::parse(app_icon).ok())
        .filter(|url| url.scheme() == FILE_SCHEME)
        .and_then(|url| url.to_file_path().ok());
    match file {
        Some(path) => path.to_str().map(AppIcon::new),
        None => Some(AppIcon::new(app_icon)),
    }
}

fn lasting(expire_timeout: i32) -> Duration {
    u64::try_from(expire_timeout)
        .ok()
        .filter(|milliseconds| *milliseconds > 0)
        .map_or(LASTS_WHEN_UNSET, Duration::from_millis)
}

fn stopped(cause: impl Display) -> fdo::Error {
    fdo::Error::Failed(format!("the notification service stopped: {cause}"))
}
