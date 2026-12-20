// SPDX-License-Identifier: GPL-3.0-only
mod arrivals;
mod markup;
mod open;
mod server;
#[cfg(test)]
mod tests;

use crate::apps::AppIcon;
pub use arrivals::{NotificationArrival, follow_arrivals};
use async_io::Timer;
use futures_lite::{Stream, StreamExt, future};
pub use markup::{Emphasis, TextRun};
use open::{Announcement, ClosedBecause, OpenNotifications};
use server::{Request, ServedName};
use std::num::NonZeroU32;
use std::pin::pin;
use std::time::Instant;
use zbus::Connection;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotificationId(NonZeroU32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub id: NotificationId,
    pub content: NotificationContent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationContent {
    pub app_name: String,
    pub app_icon: Option<AppIcon>,
    pub summary: String,
    pub body: Vec<TextRun>,
    pub urgency: Urgency,
    pub has_default_action: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urgency {
    Low,
    Normal,
    Critical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationCommand {
    Close(NotificationId),
    Invoke(NotificationId),
}

enum Event {
    Requested(Request),
    Commanded(NotificationCommand),
    TimeUp(Instant),
}

pub async fn serve(
    session: &Connection,
    commands: impl Stream<Item = NotificationCommand>,
    report: impl Fn(Vec<Notification>),
) {
    let (served, requests) = match server::serve(session).await {
        Ok(served) => served,
        Err(failure) => {
            log::warn!("notifications cannot be shown: {failure}");
            return;
        }
    };
    let mut commands = pin!(commands);
    let mut open = OpenNotifications::default();
    report(open.shown());
    loop {
        let requested = async { requests.recv().await.ok().map(Event::Requested) };
        let commanded = async { commands.next().await.map(Event::Commanded) };
        let expiry = open.next_expiry().map_or_else(Timer::never, Timer::at);
        let time_up = async { Some(Event::TimeUp(expiry.await)) };
        let Some(event) = future::or(requested, future::or(commanded, time_up)).await else {
            return;
        };
        let announcements = match event {
            Event::Requested(Request::Notify { arrival, reply }) => {
                let app_name = arrival.content.app_name.clone();
                let app_icon = arrival.content.app_icon.clone();
                let id = open.accept(arrival, Instant::now());
                if let Err(refusal) = reply.send(id).await {
                    log::debug!("the app left before it learned its notification id: {refusal}");
                }
                let arrived = NotificationArrival {
                    id,
                    app_name,
                    app_icon,
                };
                if let Err(failure) = served.announce_arrival(&arrived).await {
                    log::warn!(
                        "a notification of {} cannot be announced: {failure}",
                        arrived.app_name
                    );
                }
                Vec::new()
            }
            Event::Requested(Request::Close(id)) => open
                .close(id, ClosedBecause::ClosedByApp)
                .into_iter()
                .collect(),
            Event::Commanded(NotificationCommand::Close(id)) => open
                .close(id, ClosedBecause::Dismissed)
                .into_iter()
                .collect(),
            Event::Commanded(NotificationCommand::Invoke(id)) => open.invoke(id),
            Event::TimeUp(now) => open.expire(now),
        };
        report(open.shown());
        announce(&served, announcements).await;
    }
}

async fn announce(served: &ServedName, announcements: Vec<Announcement>) {
    for announcement in announcements {
        if let Err(failure) = served.announce(announcement).await {
            log::warn!("{announcement:?} cannot be announced on the bus: {failure}");
        }
    }
}
