// SPDX-License-Identifier: GPL-3.0-only
use super::{EntryProperties, Layout, MenuAction, MenuEntry, Toggle, entries, without_mnemonics};
use std::collections::HashMap;
use zbus::zvariant::serialized::Context;
use zbus::zvariant::{self, LE, OwnedValue, Value};

fn sent(
    id: i32,
    properties: EntryProperties,
    children: Vec<OwnedValue>,
) -> zvariant::Result<OwnedValue> {
    OwnedValue::try_from(Layout {
        id,
        properties,
        children,
    })
}

fn labelled(label: &str) -> EntryProperties {
    EntryProperties {
        label: Some(label.to_owned()),
        ..EntryProperties::default()
    }
}

fn action(id: i32, label: &str, children: Vec<MenuEntry>) -> MenuEntry {
    MenuEntry::Action(MenuAction {
        id,
        label: label.to_owned(),
        enabled: true,
        toggle: None,
        children,
    })
}

#[test]
fn mnemonic_marks_vanish_and_doubled_marks_stay_as_one() {
    assert_eq!(without_mnemonics("_Quit"), "Quit");
    assert_eq!(without_mnemonics("Save__as_backup"), "Save_asbackup");
}

#[test]
fn hidden_entries_are_left_out() -> zvariant::Result<()> {
    let hidden = EntryProperties {
        visible: Some(false),
        ..labelled("Debug")
    };
    let children = vec![
        sent(3, hidden, Vec::new())?,
        sent(4, labelled("_Quit"), Vec::new())?,
    ];
    assert_eq!(entries(children), vec![action(4, "Quit", Vec::new())]);
    Ok(())
}

#[test]
fn separators_toggles_and_submenus_keep_their_shape() -> zvariant::Result<()> {
    let separator = EntryProperties {
        kind: Some("separator".to_owned()),
        ..EntryProperties::default()
    };
    let muted = EntryProperties {
        toggle_type: Some("checkmark".to_owned()),
        toggle_state: Some(1),
        enabled: Some(false),
        ..labelled("Mute notifications")
    };
    let networks = vec![sent(9, labelled("Wi-Fi"), Vec::new())?];
    let children = vec![
        sent(5, separator, Vec::new())?,
        sent(6, muted, Vec::new())?,
        sent(7, labelled("Networks"), networks)?,
    ];
    assert_eq!(
        entries(children),
        vec![
            MenuEntry::Separator,
            MenuEntry::Action(MenuAction {
                id: 6,
                label: "Mute notifications".to_owned(),
                enabled: false,
                toggle: Some(Toggle::Checkmark { on: true }),
                children: Vec::new(),
            }),
            action(7, "Networks", vec![action(9, "Wi-Fi", Vec::new())]),
        ]
    );
    Ok(())
}

#[test]
fn a_layout_reply_reads_like_the_wire_sends_it() -> zvariant::Result<()> {
    let root_properties = HashMap::from([
        ("label", Value::from("Tray")),
        ("children-display", Value::from("submenu")),
    ]);
    let children = vec![sent(4, labelled("_Quit"), Vec::new())?];
    let reply = (1_u32, (0_i32, root_properties, children));
    let encoded = zvariant::to_bytes(Context::new_dbus(LE, 0), &reply)?;
    let (decoded, _) = encoded.deserialize::<(u32, Layout)>()?;
    let root = decoded.1;
    assert_eq!(root.properties.label.as_deref(), Some("Tray"));
    assert_eq!(root.properties.enabled, None);
    assert_eq!(entries(root.children), vec![action(4, "Quit", Vec::new())]);
    Ok(())
}
