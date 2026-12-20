// SPDX-License-Identifier: GPL-3.0-only
use super::NotificationId;
use super::server::{NAME, PATH, icon_of};
use crate::apps::AppIcon;
use futures_lite::StreamExt;
use std::num::NonZeroU32;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface};

// Announced by this shell's notification server beside the notification interface, so other
// programs of the session learn which app notified without reading what it said.
const INTERFACE: &str = "local.HyprlandShell.NotificationArrivals";
const NO_ICON: &str = "";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationArrival {
    pub id: NotificationId,
    pub app_name: String,
    pub app_icon: Option<AppIcon>,
}

pub struct ArrivalAnnouncer;

#[interface(name = "local.HyprlandShell.NotificationArrivals")]
impl ArrivalAnnouncer {
    #[zbus(signal)]
    async fn arrived(
        emitter: &SignalEmitter<'_>,
        id: u32,
        app_name: &str,
        app_icon: &str,
    ) -> zbus::Result<()>;
}

impl ArrivalAnnouncer {
    pub async fn announce(
        emitter: &SignalEmitter<'_>,
        arrival: &NotificationArrival,
    ) -> zbus::Result<()> {
        let icon = arrival.app_icon.as_ref().map_or(NO_ICON, AppIcon::as_str);
        Self::arrived(emitter, arrival.id.0.get(), &arrival.app_name, icon).await
    }
}

#[zbus::proxy(
    interface = "local.HyprlandShell.NotificationArrivals",
    default_service = "org.freedesktop.Notifications",
    default_path = "/org/freedesktop/Notifications"
)]
trait Arrivals {
    #[zbus(signal)]
    fn arrived(&self, id: u32, app_name: String, app_icon: String) -> zbus::Result<()>;
}

pub async fn follow_arrivals(session: &Connection, report: impl Fn(NotificationArrival)) {
    let mut arrivals = match receive_arrivals(session).await {
        Ok(arrivals) => arrivals,
        Err(failure) => {
            log::warn!(
                "notifications of {NAME} at {PATH} cannot be followed through {INTERFACE}: {failure}"
            );
            return;
        }
    };
    while let Some(arrived) = arrivals.next().await {
        let arrival = arrived.args().map(|args| {
            NonZeroU32::new(args.id).map(|id| NotificationArrival {
                id: NotificationId(id),
                app_name: args.app_name,
                app_icon: icon_of(&args.app_icon),
            })
        });
        match arrival {
            Ok(Some(arrival)) => report(arrival),
            Ok(None) => log::debug!("an arrival without a notification id was ignored"),
            Err(failure) => log::debug!("an arrival cannot be read: {failure}"),
        }
    }
}

async fn receive_arrivals(session: &Connection) -> zbus::Result<ArrivedStream> {
    ArrivalsProxy::new(session).await?.receive_arrived().await
}
