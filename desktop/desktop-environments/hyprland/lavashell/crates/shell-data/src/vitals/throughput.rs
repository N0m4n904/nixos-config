// SPDX-License-Identifier: GPL-3.0-only
use crate::quantity::BytesPerSecond;
use std::time::Duration;

// Virtual links that only mirror traffic already counted on a physical one.
const MIRRORING_INTERFACES: &[&str] = &[
    "lo",
    "docker",
    "veth",
    "virbr",
    "br-",
    "tailscale",
    "podman",
    "vnet",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counters {
    pub received: u64,
    pub sent: u64,
}

pub fn counters() -> Option<Counters> {
    let devices = procfs::net::dev_status().ok()?;
    Some(total(devices.values().map(|device| {
        (
            device.name.as_str(),
            Counters {
                received: device.recv_bytes,
                sent: device.sent_bytes,
            },
        )
    })))
}

pub fn total<'name>(devices: impl Iterator<Item = (&'name str, Counters)>) -> Counters {
    devices
        .filter(|(name, _)| {
            !MIRRORING_INTERFACES
                .iter()
                .any(|prefix| name.starts_with(prefix))
        })
        .fold(
            Counters {
                received: 0,
                sent: 0,
            },
            |sum, (_, counters)| Counters {
                received: sum.received.saturating_add(counters.received),
                sent: sum.sent.saturating_add(counters.sent),
            },
        )
}

pub fn rates(
    before: Counters,
    after: Counters,
    elapsed: Duration,
) -> (Option<BytesPerSecond>, Option<BytesPerSecond>) {
    let rate =
        |before: u64, after: u64| BytesPerSecond::over(after.saturating_sub(before), elapsed);
    (
        rate(before.received, after.received),
        rate(before.sent, after.sent),
    )
}
