// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::{Adapter, Device};
use std::cmp::Ordering;

#[derive(Debug, Default, PartialEq)]
pub struct DeviceGroups<'a> {
    pub connected: Vec<&'a Device>,
    pub paired: Vec<&'a Device>,
    pub available: Vec<&'a Device>,
}

impl Adapter {
    #[must_use]
    pub fn device_groups(&self) -> DeviceGroups<'_> {
        let mut groups = DeviceGroups::default();
        for device in &self.devices {
            let group = if device.state.is_connected() {
                &mut groups.connected
            } else if device.paired {
                &mut groups.paired
            } else {
                &mut groups.available
            };
            group.push(device);
        }
        groups.connected.sort_by(|one, other| by_name(one, other));
        groups.paired.sort_by(|one, other| by_name(one, other));
        groups
            .available
            .sort_by(|one, other| other.named().cmp(&one.named()).then(by_name(one, other)));
        groups
    }
}

impl DeviceGroups<'_> {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.connected.is_empty() && self.paired.is_empty() && self.available.is_empty()
    }
}

impl Device {
    fn named(&self) -> bool {
        (self.device_name.as_ref()).is_some_and(|name| *name != self.address)
    }
}

fn by_name(one: &Device, other: &Device) -> Ordering {
    (one.name.to_lowercase().cmp(&other.name.to_lowercase()))
        .then_with(|| one.address.cmp(&other.address))
}
