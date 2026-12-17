// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::TrayItemId;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{self, Dict, OwnedObjectPath, OwnedValue, Type, Value};

// https://github.com/AyatanaIndicators/libdbusmenu/blob/master/libdbusmenu-glib/dbus-menu.xml (checked 2026-12-17)
const ROOT: i32 = 0;
const WHOLE_TREE: i32 = -1;
const CLICKED: &str = "clicked";
const SEPARATOR: &str = "separator";
const CHECKMARK: &str = "checkmark";
const RADIO: &str = "radio";
const TOGGLED_ON: i32 = 1;
const MNEMONIC_MARK: char = '_';

#[zbus::proxy(interface = "com.canonical.dbusmenu")]
trait Menu {
    fn get_layout(
        &self,
        parent_id: i32,
        recursion_depth: i32,
        property_names: &[&str],
    ) -> zbus::Result<(u32, Layout)>;
    fn event(&self, id: i32, event_id: &str, data: &Value<'_>, timestamp: u32) -> zbus::Result<()>;
    fn about_to_show(&self, id: i32) -> zbus::Result<bool>;
}

#[derive(Clone, Debug, Deserialize, Type, Value, OwnedValue)]
struct Layout {
    id: i32,
    properties: EntryProperties,
    children: Vec<OwnedValue>,
}

#[derive(Clone, Debug, Default, Deserialize, Type, Value, OwnedValue)]
#[zvariant(signature = "dict", rename_all = "kebab-case")]
#[serde(try_from = "SentProperties")]
struct EntryProperties {
    #[zvariant(rename = "type")]
    kind: Option<String>,
    label: Option<String>,
    enabled: Option<bool>,
    visible: Option<bool>,
    toggle_type: Option<String>,
    toggle_state: Option<i32>,
}

#[derive(Deserialize)]
#[serde(transparent)]
struct SentProperties(HashMap<String, OwnedValue>);

impl TryFrom<SentProperties> for EntryProperties {
    type Error = zvariant::Error;

    fn try_from(sent: SentProperties) -> zvariant::Result<Self> {
        Self::try_from(Value::from(Dict::from(sent.0)))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEntry {
    Separator,
    Action(MenuAction),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuAction {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub toggle: Option<Toggle>,
    pub children: Vec<MenuEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Checkmark { on: bool },
    Radio { on: bool },
}

async fn proxy(
    session: &Connection,
    item: &TrayItemId,
    menu: &OwnedObjectPath,
) -> zbus::Result<MenuProxy<'static>> {
    MenuProxy::builder(session)
        .destination(item.service.clone())?
        .path(menu.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

pub async fn read(
    session: &Connection,
    item: &TrayItemId,
    menu: &OwnedObjectPath,
) -> zbus::Result<Vec<MenuEntry>> {
    let menu = proxy(session, item, menu).await?;
    if let Err(failure) = menu.about_to_show(ROOT).await {
        log::debug!("the menu of {item:?} was not told it opens: {failure}");
    }
    let root = menu.get_layout(ROOT, WHOLE_TREE, &[]).await?.1;
    Ok(entries(root.children))
}

pub async fn choose(
    session: &Connection,
    item: &TrayItemId,
    menu: &OwnedObjectPath,
    entry: i32,
) -> zbus::Result<()> {
    proxy(session, item, menu)
        .await?
        .event(entry, CLICKED, &Value::I32(0), seconds_since_epoch())
        .await
}

fn seconds_since_epoch() -> u32 {
    (SystemTime::now().duration_since(UNIX_EPOCH).ok())
        .and_then(|elapsed| u32::try_from(elapsed.as_secs()).ok())
        .unwrap_or_default()
}

fn entries(children: Vec<OwnedValue>) -> Vec<MenuEntry> {
    (children.into_iter())
        .filter_map(|child| match Layout::try_from(child) {
            Ok(layout) => Some(layout),
            Err(failure) => {
                log::debug!("a menu entry cannot be read: {failure}");
                None
            }
        })
        .filter_map(entry)
        .collect()
}

fn entry(layout: Layout) -> Option<MenuEntry> {
    let properties = layout.properties;
    if properties.visible == Some(false) {
        return None;
    }
    if properties.kind.as_deref() == Some(SEPARATOR) {
        return Some(MenuEntry::Separator);
    }
    let on = properties.toggle_state == Some(TOGGLED_ON);
    let toggle = match properties.toggle_type.as_deref() {
        Some(CHECKMARK) => Some(Toggle::Checkmark { on }),
        Some(RADIO) => Some(Toggle::Radio { on }),
        _ => None,
    };
    Some(MenuEntry::Action(MenuAction {
        id: layout.id,
        label: without_mnemonics(properties.label.as_deref().unwrap_or_default()),
        enabled: properties.enabled.unwrap_or(true),
        toggle,
        children: entries(layout.children),
    }))
}

fn without_mnemonics(label: &str) -> String {
    let mut plain = String::with_capacity(label.len());
    let mut characters = label.chars();
    while let Some(character) = characters.next() {
        if character != MNEMONIC_MARK {
            plain.push(character);
        } else if let Some(escaped) = characters.next() {
            plain.push(escaped);
        }
    }
    plain
}
