// SPDX-License-Identifier: GPL-3.0-only
use super::icon::{Pixmap, TrayIcon};
use super::{Activation, TrayItem, TrayItemId};
use std::path::PathBuf;
use zbus::Connection;
use zbus::names::BusName;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

// An item that registers with its bus name alone lives at this path.
// https://www.freedesktop.org/wiki/Specifications/StatusNotifierItem/StatusNotifierWatcher/ (checked 2026-12-17)
pub const DEFAULT_ITEM_PATH: &str = "/StatusNotifierItem";

#[zbus::proxy(interface = "org.kde.StatusNotifierItem")]
pub trait StatusNotifierItem {
    fn activate(&self, x: i32, y: i32) -> zbus::Result<()>;
    #[zbus(property)]
    fn id(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn title(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn icon_name(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn icon_pixmap(&self) -> zbus::Result<Vec<(i32, i32, Vec<u8>)>>;
    #[zbus(property)]
    fn icon_theme_path(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn item_is_menu(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn menu(&self) -> zbus::Result<OwnedObjectPath>;
}

impl TrayItemId {
    #[must_use]
    pub fn parse(registered: &str) -> Option<Self> {
        let (service, path) = match registered.find('/') {
            Some(slash) => registered.split_at(slash),
            None => (registered, DEFAULT_ITEM_PATH),
        };
        Some(Self {
            service: BusName::try_from(service).ok()?.into(),
            path: ObjectPath::try_from(path).ok()?.into(),
        })
    }
}

pub async fn proxy(
    session: &Connection,
    id: &TrayItemId,
) -> zbus::Result<StatusNotifierItemProxy<'static>> {
    StatusNotifierItemProxy::builder(session)
        .destination(id.service.clone())?
        .path(id.path.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

pub async fn read(session: &Connection, id: TrayItemId) -> zbus::Result<TrayItem> {
    let item = proxy(session, &id).await?;
    let title = match item.title().await {
        Ok(title) if !title.is_empty() => title,
        _ => item.id().await?,
    };
    let name = item.icon_name().await.ok().filter(|name| !name.is_empty());
    let theme_path = (item.icon_theme_path().await.ok())
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let pixmaps = (item.icon_pixmap().await.unwrap_or_default().into_iter())
        .filter_map(|(width, height, argb)| Pixmap::new(width, height, argb))
        .collect();
    let menu = item.menu().await.ok().filter(|menu| menu.as_str() != "/");
    let activation = if item.item_is_menu().await.unwrap_or(false) {
        Activation::OpensMenu
    } else {
        Activation::Activates
    };
    Ok(TrayItem {
        id,
        title,
        icon: TrayIcon::new(name, theme_path, pixmaps),
        menu,
        activation,
    })
}
