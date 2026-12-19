// SPDX-License-Identifier: GPL-3.0-only
use super::markup::text_runs;
use super::open::{Announcement, Arrival, ClosedBecause, OpenNotifications};
use super::*;
use std::time::Duration;

const SHORT: Duration = Duration::from_secs(2);
const LONG: Duration = Duration::from_secs(6);

fn content(summary: &str, has_default_action: bool) -> NotificationContent {
    NotificationContent {
        app_name: "Signal".to_owned(),
        app_icon: None,
        summary: summary.to_owned(),
        body: Vec::new(),
        urgency: Urgency::Normal,
        has_default_action,
    }
}

fn arrival(summary: &str, lasts: Duration) -> Arrival {
    Arrival {
        replaces: None,
        content: content(summary, false),
        lasts,
    }
}

fn summaries(open: &OpenNotifications) -> Vec<String> {
    (open.shown().into_iter())
        .map(|notification| notification.content.summary)
        .collect()
}

fn run(text: &str, bold: bool, italic: bool) -> TextRun {
    TextRun {
        text: text.to_owned(),
        emphasis: Emphasis { bold, italic },
    }
}

#[test]
fn notifications_get_distinct_ids_and_show_oldest_first() {
    let (mut open, now) = (OpenNotifications::default(), Instant::now());
    let first = open.accept(arrival("Anna", LONG), now);
    let second = open.accept(arrival("Battery low", LONG), now);
    assert_ne!(first, second);
    assert_eq!(summaries(&open), ["Anna", "Battery low"]);
}

#[test]
fn a_replacement_keeps_the_id_and_place_and_restarts_the_time() {
    let (mut open, now) = (OpenNotifications::default(), Instant::now());
    let download = open.accept(arrival("Downloading", SHORT), now);
    assert_ne!(open.accept(arrival("Anna", LONG), now), download);
    let replacement = Arrival {
        replaces: Some(download),
        ..arrival("Download finished", LONG)
    };
    assert_eq!(open.accept(replacement, now + SHORT), download);
    assert_eq!(summaries(&open), ["Download finished", "Anna"]);
    assert_eq!(open.next_expiry(), Some(now + LONG));
}

#[test]
fn replacing_a_closed_notification_opens_a_new_one() {
    let (mut open, now) = (OpenNotifications::default(), Instant::now());
    let gone = open.accept(arrival("Anna", LONG), now);
    assert!(open.close(gone, ClosedBecause::ClosedByApp).is_some());
    let replacement = Arrival {
        replaces: Some(gone),
        ..arrival("Anna again", LONG)
    };
    assert_ne!(open.accept(replacement, now), gone);
}

#[test]
fn only_due_notifications_expire() {
    let (mut open, now) = (OpenNotifications::default(), Instant::now());
    let short = open.accept(arrival("Short", SHORT), now);
    let long = open.accept(arrival("Long", LONG), now);
    assert_eq!(
        open.expire(now + SHORT),
        [Announcement::Closed(short, ClosedBecause::Expired)]
    );
    assert_eq!(summaries(&open), ["Long"]);
    assert_eq!(
        open.expire(now + LONG),
        [Announcement::Closed(long, ClosedBecause::Expired)]
    );
}

#[test]
fn closing_an_unknown_notification_announces_nothing() {
    let mut open = OpenNotifications::default();
    let id = open.accept(arrival("Anna", LONG), Instant::now());
    assert!(open.close(id, ClosedBecause::Dismissed).is_some());
    assert_eq!(open.close(id, ClosedBecause::Dismissed), None);
}

#[test]
fn invoking_runs_the_default_action_before_the_card_closes() {
    let mut open = OpenNotifications::default();
    let with_action = Arrival {
        content: content("Anna", true),
        ..arrival("", LONG)
    };
    let id = open.accept(with_action, Instant::now());
    assert_eq!(
        open.invoke(id),
        [
            Announcement::DefaultActionInvoked(id),
            Announcement::Closed(id, ClosedBecause::Dismissed),
        ]
    );
}

#[test]
fn invoking_without_a_default_action_only_closes() {
    let mut open = OpenNotifications::default();
    let id = open.accept(arrival("Battery low", LONG), Instant::now());
    assert_eq!(
        open.invoke(id),
        [Announcement::Closed(id, ClosedBecause::Dismissed)]
    );
}

#[test]
fn markup_keeps_bold_and_italic_and_flattens_the_rest() {
    let markup = "<b>report.pdf</b> saved to <a href=\"file:///tmp\"><u>Downloads</u></a>. \
                  <i>Open <b>folder</b></i>";
    assert_eq!(
        text_runs(markup),
        [
            run("report.pdf", true, false),
            run(" saved to ", false, false),
            run("Downloads", false, false),
            run(". ", false, false),
            run("Open ", false, true),
            run("folder", true, true),
        ]
    );
}

#[test]
fn escaped_characters_are_read_as_text() {
    assert_eq!(
        text_runs("Tom &amp; Jerry &lt;3"),
        [run("Tom & Jerry <3", false, false)]
    );
}

#[test]
fn malformed_markup_is_shown_as_written() {
    assert_eq!(
        text_runs("Tom & <b>Jerry"),
        [run("Tom & <b>Jerry", false, false)]
    );
}

#[test]
fn an_empty_body_has_no_runs() {
    assert_eq!(text_runs(""), []);
}
