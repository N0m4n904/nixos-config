// SPDX-License-Identifier: GPL-3.0-only
use async_io::Timer;
use futures_lite::StreamExt;
use jiff::{RoundMode, ToSpan, Unit, ZonedDateTime, ZonedDateTimeRound};
use std::time::Duration;

pub async fn follow(report: impl Fn(ZonedDateTime)) {
    loop {
        let now = ZonedDateTime::now();
        report(now.clone());
        let Some(wait) = until_next_second(&now) else {
            log::warn!("the clock cannot tell when the next second starts");
            return;
        };
        if Timer::after(wait).next().await.is_none() {
            return;
        }
    }
}

fn until_next_second(now: &ZonedDateTime) -> Option<Duration> {
    let this_second = ZonedDateTimeRound::new()
        .smallest(Unit::Second)
        .mode(RoundMode::Trunc);
    let next = now.round(this_second).ok()?.checked_add(1.second()).ok()?;
    Duration::try_from(now.duration_until(&next)).ok()
}
