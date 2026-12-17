// SPDX-License-Identifier: GPL-3.0-only
mod icon;
mod item;
mod menu;
#[cfg(test)]
mod tests;
mod watcher;

use crate::bus::{self, Changes, SignalRule};
use futures_lite::{Stream, future};
pub use icon::{IconImage, Pixmap, TrayIcon};
pub use menu::{MenuAction, MenuEntry, Toggle};
use watcher::{HostedWatcher, WATCHER_NAME, WatcherProxy};
use zbus::Connection;
use zbus::names::OwnedBusName;
use zbus::zvariant::OwnedObjectPath;

const ITEM_INTERFACE: &str = "org.kde.StatusNotifierItem";
const ITEM_CHANGES: [&str; 4] = ["NewIcon", "NewTitle", "NewStatus", "NewToolTip"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayItemId {
    pub service: OwnedBusName,
    pub path: OwnedObjectPath,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayItem {
    pub id: TrayItemId,
    pub title: String,
    pub icon: Option<TrayIcon>,
    menu: Option<OwnedObjectPath>,
    activation: Activation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activation {
    Activates,
    OpensMenu,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayMenu {
    pub item: TrayItemId,
    pub entries: Vec<MenuEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    Activate(TrayItemId),
    ShowMenu(TrayItemId),
    ChooseMenuEntry { item: TrayItemId, entry: i32 },
}

pub async fn follow(
    session: &Connection,
    commands: impl Stream<Item = TrayCommand>,
    report: impl Fn(Vec<TrayItem>),
    show_menu: impl Fn(TrayMenu),
) {
    let (hosted, watcher, changes) = match connect(session).await {
        Ok(connected) => connected,
        Err(failure) => {
            log::warn!("tray items cannot be followed: {failure}");
            report(Vec::new());
            return;
        }
    };
    let forgetting = async {
        match hosted {
            Some(hosted) => hosted.forget_items_of_vanished_owners().await,
            None => future::pending().await,
        }
    };
    let read = async || items(session, &watcher).await;
    let obey =
        async |items: &Vec<TrayItem>, command| obey(session, items, command, &show_menu).await;
    future::or(
        forgetting,
        bus::serve(changes, commands, read, obey, report),
    )
    .await;
}

async fn connect(
    session: &Connection,
) -> zbus::Result<(Option<HostedWatcher>, WatcherProxy<'static>, Changes)> {
    let mut rules = vec![
        SignalRule::new(WATCHER_NAME, "StatusNotifierItemRegistered"),
        SignalRule::new(WATCHER_NAME, "StatusNotifierItemUnregistered"),
    ];
    rules.extend(ITEM_CHANGES.map(|member| SignalRule::new(ITEM_INTERFACE, member)));
    let changes = bus::changes(session, &rules).await?;
    let hosted = watcher::host_unless_running(session).await?;
    let watcher = watcher::proxy(session).await?;
    watcher::register_host(session, &watcher).await?;
    Ok((hosted, watcher, changes))
}

async fn items(session: &Connection, watcher: &WatcherProxy<'_>) -> Vec<TrayItem> {
    let registered = match watcher.registered_status_notifier_items().await {
        Ok(registered) => registered,
        Err(failure) => {
            log::warn!("the tray watcher cannot list its items: {failure}");
            return Vec::new();
        }
    };
    let mut items = Vec::new();
    for id in registered
        .iter()
        .filter_map(|entry| TrayItemId::parse(entry))
    {
        match item::read(session, id.clone()).await {
            Ok(item) => items.push(item),
            Err(failure) => log::debug!("the tray item {id:?} cannot be read: {failure}"),
        }
    }
    items
}

async fn obey(
    session: &Connection,
    items: &[TrayItem],
    command: TrayCommand,
    show_menu: &impl Fn(TrayMenu),
) {
    let (id, result) = match command {
        TrayCommand::Activate(id) => {
            let result = activate(session, items, &id, show_menu).await;
            (id, result)
        }
        TrayCommand::ShowMenu(id) => {
            let result = open_menu(session, items, &id, show_menu).await;
            (id, result)
        }
        TrayCommand::ChooseMenuEntry { item, entry } => {
            let result = match menu_of(items, &item) {
                Some(menu) => menu::choose(session, &item, menu, entry).await,
                None => Ok(()),
            };
            (item, result)
        }
    };
    if let Err(failure) = result {
        log::warn!("the tray item {id:?} refused a command: {failure}");
    }
}

async fn activate(
    session: &Connection,
    items: &[TrayItem],
    id: &TrayItemId,
    show_menu: &impl Fn(TrayMenu),
) -> zbus::Result<()> {
    let opens_menu = (items.iter())
        .find(|item| item.id == *id)
        .is_some_and(|item| item.activation == Activation::OpensMenu);
    if opens_menu {
        return open_menu(session, items, id, show_menu).await;
    }
    item::proxy(session, id).await?.activate(0, 0).await
}

async fn open_menu(
    session: &Connection,
    items: &[TrayItem],
    id: &TrayItemId,
    show_menu: &impl Fn(TrayMenu),
) -> zbus::Result<()> {
    let Some(menu) = menu_of(items, id) else {
        return Ok(());
    };
    let entries = menu::read(session, id, menu).await?;
    show_menu(TrayMenu {
        item: id.clone(),
        entries,
    });
    Ok(())
}

fn menu_of<'a>(items: &'a [TrayItem], id: &TrayItemId) -> Option<&'a OwnedObjectPath> {
    (items.iter())
        .find(|item| item.id == *id)
        .and_then(|item| item.menu.as_ref())
}
