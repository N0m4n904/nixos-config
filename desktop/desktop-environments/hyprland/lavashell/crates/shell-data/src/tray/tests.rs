// SPDX-License-Identifier: GPL-3.0-only
use super::TrayItemId;
use super::icon::{IconImage, Pixmap, TrayIcon};
use super::watcher::{RegisteredItems, registered_entry};

const OPAQUE_RED_ARGB: [u8; 4] = [0xff, 0xff, 0x00, 0x00];

fn pixmap(size: i32) -> Option<Pixmap> {
    let pixels = usize::try_from(size * size).ok()?;
    Pixmap::new(size, size, OPAQUE_RED_ARGB.repeat(pixels))
}

#[test]
fn an_item_registered_by_bus_name_alone_lives_at_the_default_path() {
    let id = TrayItemId::parse("org.kde.StatusNotifierItem-2481-1");
    assert_eq!(
        id.map(|id| (id.service.to_string(), id.path.to_string())),
        Some((
            "org.kde.StatusNotifierItem-2481-1".to_owned(),
            "/StatusNotifierItem".to_owned()
        ))
    );
}

#[test]
fn an_item_registered_by_path_keeps_its_sender_and_path() {
    let entry = registered_entry(":1.87", "/org/ayatana/NotificationItem/nm_applet");
    let id = TrayItemId::parse(&entry);
    assert_eq!(
        id.map(|id| (id.service.to_string(), id.path.to_string())),
        Some((
            ":1.87".to_owned(),
            "/org/ayatana/NotificationItem/nm_applet".to_owned()
        ))
    );
}

#[test]
fn an_entry_without_a_valid_bus_name_names_no_item() {
    assert_eq!(TrayItemId::parse("not a bus name/StatusNotifierItem"), None);
}

#[test]
fn a_vanished_owner_takes_only_its_own_items_along() {
    let mut registered = RegisteredItems::new();
    let kept = "org.kde.StatusNotifierItem-2481-1".to_owned();
    let vanished = registered_entry(":1.87", "/org/ayatana/NotificationItem/nm_applet");
    registered.entries.extend([kept.clone(), vanished.clone()]);
    assert_eq!(registered.forget(":1.87"), vec![vanished]);
    assert_eq!(registered.entries, vec![kept]);
}

#[test]
fn a_pixmap_whose_bytes_do_not_match_its_size_is_refused() {
    assert_eq!(Pixmap::new(2, 2, OPAQUE_RED_ARGB.to_vec()), None);
}

#[test]
fn pixmap_pixels_turn_from_argb_into_rgba() {
    assert_eq!(
        pixmap(1).map(|pixmap| pixmap.straight_rgba()),
        Some(vec![[0xff, 0x00, 0x00, 0xff]])
    );
}

#[test]
fn the_smallest_pixmap_that_covers_the_wanted_size_is_picked() {
    let pixmaps = [16, 48, 22].into_iter().filter_map(pixmap).collect();
    let icon = TrayIcon::new(None, None, pixmaps);
    let width = icon.and_then(|icon| match icon.image(20) {
        Some(IconImage::Pixels(pixmap)) => Some(pixmap.width),
        _ => None,
    });
    assert_eq!(width, Some(22));
}

#[test]
fn without_a_large_enough_pixmap_the_largest_is_picked() {
    let pixmaps = [16, 22].into_iter().filter_map(pixmap).collect();
    let icon = TrayIcon::new(None, None, pixmaps);
    let width = icon.and_then(|icon| match icon.image(32) {
        Some(IconImage::Pixels(pixmap)) => Some(pixmap.width),
        _ => None,
    });
    assert_eq!(width, Some(22));
}

#[test]
fn an_item_without_a_name_or_pixmaps_has_no_icon() {
    assert_eq!(TrayIcon::new(None, None, Vec::new()), None);
}
