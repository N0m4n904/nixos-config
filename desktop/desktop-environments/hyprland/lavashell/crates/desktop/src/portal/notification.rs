// SPDX-License-Identifier: GPL-3.0-only
use serde::Serialize;
use std::collections::HashMap;
use zbus::Connection;
use zbus::zvariant::{Type, Value};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const METHOD: &str = "Notify";

const APP_NAME: &str = "Wallpaper";
const APP_ICON: &str = "preferences-desktop-wallpaper";
const NO_EARLIER_NOTIFICATION: u32 = 0;
const TIME_OF_THE_SERVER: i32 = -1;

// https://specifications.freedesktop.org/notification-spec/1.2/protocol.html (checked 2026-12-26):
// the arguments of Notify, in their order.
#[derive(Serialize, Type)]
#[zvariant(crate = "zbus::zvariant")]
struct Notification<'a> {
    app_name: &'a str,
    replaces_id: u32,
    app_icon: &'a str,
    summary: &'a str,
    body: &'a str,
    actions: &'a [&'a str],
    hints: HashMap<&'a str, Value<'a>>,
    expire_timeout: i32,
}

pub async fn show(session: &Connection, summary: &str, body: &str) -> zbus::Result<()> {
    let notification = Notification {
        app_name: APP_NAME,
        replaces_id: NO_EARLIER_NOTIFICATION,
        app_icon: APP_ICON,
        summary,
        body,
        actions: &[],
        hints: HashMap::new(),
        expire_timeout: TIME_OF_THE_SERVER,
    };
    let reply = session
        .call_method(Some(SERVICE), PATH, Some(SERVICE), METHOD, &notification)
        .await?;
    let id: u32 = reply.body().deserialize()?;
    log::debug!("notification {id} was shown");
    Ok(())
}
