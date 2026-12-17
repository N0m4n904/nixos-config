// SPDX-License-Identifier: GPL-3.0-only
use super::TrayItemId;
use futures_lite::StreamExt;
use zbus::fdo::{self, DBusProxy, RequestNameFlags, RequestNameReply};
use zbus::message::Header;
use zbus::object_server::{InterfaceRef, SignalEmitter};
use zbus::proxy::CacheProperties;
use zbus::{Connection, interface};

// The watcher's bus name and interface name are the same.
// https://www.freedesktop.org/wiki/Specifications/StatusNotifierItem/StatusNotifierWatcher/ (checked 2026-12-17)
pub const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const HOST_NAME_PREFIX: &str = "org.kde.StatusNotifierHost";
const PROTOCOL_VERSION: i32 = 0;

#[zbus::proxy(
    interface = "org.kde.StatusNotifierWatcher",
    default_service = "org.kde.StatusNotifierWatcher",
    default_path = "/StatusNotifierWatcher"
)]
pub trait Watcher {
    fn register_status_notifier_host(&self, service: &str) -> zbus::Result<()>;
    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> zbus::Result<Vec<String>>;
}

pub async fn proxy(session: &Connection) -> zbus::Result<WatcherProxy<'static>> {
    WatcherProxy::builder(session)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

pub async fn register_host(session: &Connection, watcher: &WatcherProxy<'_>) -> zbus::Result<()> {
    let host = format!("{HOST_NAME_PREFIX}-{}", std::process::id());
    session.request_name(host.as_str()).await?;
    watcher.register_status_notifier_host(&host).await
}

pub struct HostedWatcher {
    watcher: InterfaceRef<RegisteredItems>,
    bus: DBusProxy<'static>,
}

pub async fn host_unless_running(session: &Connection) -> zbus::Result<Option<HostedWatcher>> {
    let server = session.object_server();
    let placed = server.at(WATCHER_PATH, RegisteredItems::new()).await?;
    let reply = session
        .request_name_with_flags(WATCHER_NAME, RequestNameFlags::DoNotQueue.into())
        .await?;
    if reply == RequestNameReply::PrimaryOwner {
        return Ok(Some(HostedWatcher {
            watcher: server.interface(WATCHER_PATH).await?,
            bus: DBusProxy::new(session).await?,
        }));
    }
    if placed {
        let removed = server.remove::<RegisteredItems, _>(WATCHER_PATH).await?;
        log::debug!("another tray watcher runs, so ours was removed: {removed}");
    }
    Ok(None)
}

impl HostedWatcher {
    pub async fn forget_items_of_vanished_owners(self) {
        let mut owner_changes = match self.bus.receive_name_owner_changed().await {
            Ok(owner_changes) => owner_changes,
            Err(failure) => {
                log::warn!("the tray watcher cannot follow vanishing items: {failure}");
                return;
            }
        };
        while let Some(change) = owner_changes.next().await {
            let arguments = match change.args() {
                Ok(arguments) => arguments,
                Err(failure) => {
                    log::warn!("a bus name change cannot be read: {failure}");
                    continue;
                }
            };
            if arguments.new_owner().is_some() {
                continue;
            }
            let vanished = arguments.name().as_str();
            let emitter = self.watcher.signal_emitter();
            let forgotten = self.watcher.get_mut().await.forget(vanished);
            for entry in forgotten {
                if let Err(failure) =
                    RegisteredItems::status_notifier_item_unregistered(emitter, &entry).await
                {
                    log::warn!("the tray watcher cannot announce {entry} leaving: {failure}");
                }
            }
        }
    }
}

pub(super) struct RegisteredItems {
    pub(super) entries: Vec<String>,
    hosts: Vec<String>,
    protocol_version: i32,
}

impl RegisteredItems {
    pub(super) const fn new() -> Self {
        Self {
            entries: Vec::new(),
            hosts: Vec::new(),
            protocol_version: PROTOCOL_VERSION,
        }
    }

    pub(super) fn forget(&mut self, vanished: &str) -> Vec<String> {
        let (forgotten, kept) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|entry| {
                TrayItemId::parse(entry).is_some_and(|id| id.service.as_str() == vanished)
            });
        self.entries = kept;
        self.hosts.retain(|host| host != vanished);
        forgotten
    }
}

pub fn registered_entry(sender: &str, service: &str) -> String {
    if service.starts_with('/') {
        format!("{sender}{service}")
    } else {
        service.to_owned()
    }
}

#[interface(name = "org.kde.StatusNotifierWatcher")]
impl RegisteredItems {
    async fn register_status_notifier_item(
        &mut self,
        service: &str,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        let sender = (header.sender())
            .ok_or_else(|| fdo::Error::InvalidArgs("the item has no sender".to_owned()))?;
        let entry = registered_entry(sender.as_str(), service);
        if TrayItemId::parse(&entry).is_none() {
            return Err(fdo::Error::InvalidArgs(format!("{entry} names no item")));
        }
        if !self.entries.contains(&entry) {
            self.entries.push(entry.clone());
            Self::status_notifier_item_registered(&emitter, &entry).await?;
        }
        Ok(())
    }

    async fn register_status_notifier_host(
        &mut self,
        service: &str,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        if !self.hosts.iter().any(|host| host == service) {
            self.hosts.push(service.to_owned());
            Self::status_notifier_host_registered(&emitter).await?;
        }
        Ok(())
    }

    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.entries.clone()
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        !self.hosts.is_empty()
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        self.protocol_version
    }

    #[zbus(signal)]
    async fn status_notifier_item_registered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_item_unregistered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_host_registered(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}
