// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::goxlr::MixerCommand;
use crate::goxlr::messages::{DaemonRequest, MixerChange, Request};
use std::collections::VecDeque;

/// Sends one request at a time and lets a newer volume of a channel replace one still waiting.
#[derive(Debug, Default)]
pub struct Outbox {
    waiting: VecDeque<DaemonRequest>,
    awaits_answer: bool,
    sent: u64,
}

impl Outbox {
    pub fn ask_for_status(&mut self) {
        self.waiting.push_front(DaemonRequest::GetStatus);
    }

    pub fn put(&mut self, command: MixerCommand) {
        let request = DaemonRequest::Command(command.serial, command.change);
        match self.waiting.back_mut() {
            Some(waiting) if sets_same_volume(waiting, &request) => *waiting = request,
            _ => self.waiting.push_back(request),
        }
    }

    pub fn next_request(&mut self) -> Option<Request> {
        if self.awaits_answer {
            return None;
        }
        let data = self.waiting.pop_front()?;
        self.awaits_answer = true;
        self.sent += 1;
        Some(Request {
            id: self.sent,
            data,
        })
    }

    pub const fn take_answer(&mut self) {
        self.awaits_answer = false;
    }
}

fn sets_same_volume(earlier: &DaemonRequest, later: &DaemonRequest) -> bool {
    match (earlier, later) {
        (
            DaemonRequest::Command(earlier_mixer, MixerChange::SetVolume(earlier, _)),
            DaemonRequest::Command(later_mixer, MixerChange::SetVolume(later, _)),
        ) => earlier_mixer == later_mixer && earlier == later,
        _ => false,
    }
}
