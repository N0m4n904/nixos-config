// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::{DeviceFailure, DeviceId, PairingPrompt};
use async_channel::Sender;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeviceActivity {
    Pairing,
    Connecting,
    Disconnecting,
}

#[derive(Default)]
pub(super) struct Session {
    activities: BTreeMap<DeviceId, DeviceActivity>,
    failures: BTreeMap<DeviceId, DeviceFailure>,
    prompt: Option<PendingPrompt>,
}

struct PendingPrompt {
    shown: PairingPrompt,
    answer: Option<Sender<bool>>,
}

impl Session {
    pub(super) fn activity(&self, device: &DeviceId) -> Option<DeviceActivity> {
        self.activities.get(device).copied()
    }

    pub(super) fn failure(&self, device: &DeviceId) -> Option<DeviceFailure> {
        self.failures.get(device).copied()
    }

    pub(super) fn prompt(&self) -> Option<PairingPrompt> {
        (self.prompt.as_ref()).map(|pending| pending.shown.clone())
    }

    pub(super) fn begin(&mut self, device: DeviceId, activity: DeviceActivity) {
        self.failures.retain(|failed, _| *failed != device);
        self.activities.extend([(device, activity)]);
    }

    pub(super) fn finish(&mut self, device: &DeviceId, activity: DeviceActivity) -> bool {
        if activity == DeviceActivity::Pairing {
            self.dismiss_prompt_for(device);
        }
        let current = self.activity(device) == Some(activity);
        if current {
            self.activities.retain(|busy, _| busy != device);
        }
        current
    }

    pub(super) fn fail(&mut self, device: DeviceId, failure: DeviceFailure) {
        self.failures.extend([(device, failure)]);
    }

    pub(super) fn stop_pairing(&mut self, device: &DeviceId) -> Option<Sender<bool>> {
        self.activities
            .retain(|busy, activity| busy != device || *activity != DeviceActivity::Pairing);
        self.take_answer(device)
    }

    pub(super) fn forget(&mut self, device: &DeviceId) {
        self.activities.retain(|busy, _| busy != device);
        self.failures.retain(|failed, _| failed != device);
        self.dismiss_prompt_for(device);
    }

    pub(super) fn ask(&mut self, shown: PairingPrompt, answer: Option<Sender<bool>>) {
        self.prompt = Some(PendingPrompt { shown, answer });
    }

    pub(super) fn take_answer(&mut self, device: &DeviceId) -> Option<Sender<bool>> {
        let asked = (self.prompt.as_ref()).is_some_and(|pending| pending.shown.device == *device);
        if !asked {
            return None;
        }
        self.prompt.take().and_then(|pending| pending.answer)
    }

    pub(super) fn dismiss_prompt(&mut self) {
        self.prompt = None;
    }

    fn dismiss_prompt_for(&mut self, device: &DeviceId) {
        drop(self.take_answer(device));
    }
}
