// SPDX-License-Identifier: GPL-3.0-only
use super::*;

fn counts(apps: &[NotifyingApp]) -> Vec<(&str, usize)> {
    apps.iter()
        .map(|app| (app.name.as_str(), app.count))
        .collect()
}

#[test]
fn notifications_are_counted_per_app_in_order_of_first_arrival() {
    let mut notices = Notices::default();
    let _first = notices.take(1, "Signal".to_owned(), None);
    let _second = notices.take(2, "Steam".to_owned(), None);
    let shown = notices.take(3, "Signal".to_owned(), None);
    assert_eq!(counts(&shown), [("Signal", 2), ("Steam", 1)]);
}

#[test]
fn a_replaced_notification_is_counted_once() {
    let mut notices = Notices::default();
    let _first = notices.take(7, "Firefox".to_owned(), None);
    let shown = notices.take(7, "Firefox".to_owned(), None);
    assert_eq!(counts(&shown), [("Firefox", 1)]);
}
