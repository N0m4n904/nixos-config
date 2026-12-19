// SPDX-License-Identifier: GPL-3.0-only
use super::{Notification, NotificationContent, NotificationId};
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

pub struct Arrival {
    pub replaces: Option<NotificationId>,
    pub content: NotificationContent,
    pub lasts: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosedBecause {
    Expired,
    Dismissed,
    ClosedByApp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement {
    Closed(NotificationId, ClosedBecause),
    DefaultActionInvoked(NotificationId),
}

#[derive(Default)]
pub struct OpenNotifications {
    oldest_first: Vec<OpenNotification>,
    last_id: Option<NotificationId>,
}

struct OpenNotification {
    notification: Notification,
    expires_at: Instant,
}

impl OpenNotifications {
    pub fn accept(&mut self, arrival: Arrival, now: Instant) -> NotificationId {
        let Arrival {
            replaces,
            content,
            lasts,
        } = arrival;
        let expires_at = now + lasts;
        if let Some(replaced) = replaces.and_then(|id| self.find_mut(id)) {
            replaced.notification.content = content;
            replaced.expires_at = expires_at;
            return replaced.notification.id;
        }
        let id = self.next_id();
        self.oldest_first.push(OpenNotification {
            notification: Notification { id, content },
            expires_at,
        });
        id
    }

    pub fn close(&mut self, id: NotificationId, because: ClosedBecause) -> Option<Announcement> {
        let index = self.position(id)?;
        drop(self.oldest_first.remove(index));
        Some(Announcement::Closed(id, because))
    }

    pub fn invoke(&mut self, id: NotificationId) -> Vec<Announcement> {
        let invoked = (self.oldest_first.iter())
            .any(|open| open.notification.id == id && open.notification.content.has_default_action)
            .then_some(Announcement::DefaultActionInvoked(id));
        invoked
            .into_iter()
            .chain(self.close(id, ClosedBecause::Dismissed))
            .collect()
    }

    pub fn expire(&mut self, now: Instant) -> Vec<Announcement> {
        let (expired, kept) = std::mem::take(&mut self.oldest_first)
            .into_iter()
            .partition(|open: &OpenNotification| open.expires_at <= now);
        self.oldest_first = kept;
        (expired.into_iter())
            .map(|open| Announcement::Closed(open.notification.id, ClosedBecause::Expired))
            .collect()
    }

    pub fn next_expiry(&self) -> Option<Instant> {
        self.oldest_first.iter().map(|open| open.expires_at).min()
    }

    pub fn shown(&self) -> Vec<Notification> {
        (self.oldest_first.iter())
            .map(|open| open.notification.clone())
            .collect()
    }

    fn find_mut(&mut self, id: NotificationId) -> Option<&mut OpenNotification> {
        (self.oldest_first.iter_mut()).find(|open| open.notification.id == id)
    }

    fn position(&self, id: NotificationId) -> Option<usize> {
        (self.oldest_first.iter()).position(|open| open.notification.id == id)
    }

    fn next_id(&mut self) -> NotificationId {
        let next = (self.last_id)
            .and_then(|NotificationId(last)| last.checked_add(1))
            .unwrap_or(NonZeroU32::MIN);
        self.last_id = Some(NotificationId(next));
        NotificationId(next)
    }
}
