// SPDX-License-Identifier: GPL-3.0-only
use super::Outbox;
use crate::goxlr::messages::{DaemonRequest, MixerChange};
use crate::goxlr::{FaderName, MixerCommand, MuteState, OutputChannel};

const SERIAL: &str = "S200000000CQK";

fn command(change: MixerChange) -> MixerCommand {
    MixerCommand {
        serial: SERIAL.to_owned(),
        change,
    }
}

fn next(outbox: &mut Outbox) -> Option<DaemonRequest> {
    outbox.next_request().map(|request| request.data)
}

#[test]
fn one_request_waits_for_the_answer_to_the_one_before() {
    let mut outbox = Outbox::default();
    outbox.ask_for_status();
    outbox.ask_for_status();
    assert_eq!(next(&mut outbox), Some(DaemonRequest::GetStatus));
    assert_eq!(next(&mut outbox), None);
    outbox.take_answer();
    assert_eq!(next(&mut outbox), Some(DaemonRequest::GetStatus));
}

#[test]
fn only_the_newest_waiting_volume_of_a_channel_is_sent() {
    let mut outbox = Outbox::default();
    let quieter = MixerChange::SetVolume(OutputChannel::Music, 100);
    outbox.put(command(MixerChange::SetVolume(OutputChannel::Music, 120)));
    outbox.put(command(quieter));
    let sent = next(&mut outbox);
    assert_eq!(
        sent,
        Some(DaemonRequest::Command(SERIAL.to_owned(), quieter))
    );
    outbox.take_answer();
    assert_eq!(next(&mut outbox), None);
}

#[test]
fn volumes_around_a_mute_are_all_sent() {
    let mut outbox = Outbox::default();
    let changes = [
        MixerChange::SetVolume(OutputChannel::Music, 120),
        MixerChange::SetFaderMuteState(FaderName::C, MuteState::Unmuted),
        MixerChange::SetVolume(OutputChannel::Music, 100),
    ];
    for change in changes {
        outbox.put(command(change));
    }
    for change in changes {
        let expected = DaemonRequest::Command(SERIAL.to_owned(), change);
        assert_eq!(next(&mut outbox), Some(expected));
        outbox.take_answer();
    }
}
