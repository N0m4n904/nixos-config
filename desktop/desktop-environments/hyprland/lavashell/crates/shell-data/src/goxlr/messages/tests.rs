// SPDX-License-Identifier: GPL-3.0-only
use super::{DaemonRequest, DaemonResponse, DaemonStatus, MixerChange, Request, Response};
use crate::goxlr::{FaderName, Mixer, MuteState, OutputChannel};
use serde_json::{Value, json};

fn status(music: u8, mute_type: &str, mute_state: &str) -> Value {
    let volumes = json!({
        "Mic": 180, "LineIn": 0, "Console": 128, "System": 90, "Game": 255, "Chat": 140,
        "Sample": 60, "Music": music, "Headphones": 200, "MicMonitor": 0, "LineOut": 100
    });
    let fader = |channel, mute_type, mute_state| {
        json!({
            "channel": channel, "mute_type": mute_type, "scribble": null, "mute_state": mute_state
        })
    };
    json!({
        "config": { "daemon_version": "1.2.4" },
        "mixers": {
            "S200000000CQK": {
                "fader_status": {
                    "A": fader("LineIn", "All", "MutedToX"),
                    "B": fader("Chat", "All", "Unmuted"),
                    "C": fader("Music", mute_type, mute_state),
                    "D": fader("System", "All", "Unmuted")
                },
                "levels": { "submix_supported": false, "volumes": volumes, "bleep": -20 }
            }
        }
    })
}

fn mixer(status: Value) -> serde_json::Result<Option<Mixer>> {
    serde_json::from_value::<DaemonStatus>(status).map(DaemonStatus::into_mixer)
}

fn music_is_muted(mute_type: &str, mute_state: &str) -> serde_json::Result<Option<bool>> {
    let mixer = mixer(status(181, mute_type, mute_state))?;
    Ok(mixer
        .and_then(|mixer| mixer.fader(OutputChannel::Music))
        .map(|fader| fader.muted))
}

#[test]
fn a_status_tells_volumes_and_faders() -> serde_json::Result<()> {
    let mixer = mixer(status(181, "All", "Unmuted"))?;
    let volume = |channel| mixer.as_ref().map(|mixer| mixer.volume(channel));
    assert_eq!(volume(OutputChannel::Music), Some(181));
    assert_eq!(volume(OutputChannel::Game), Some(255));
    let has_fader = |channel| {
        mixer
            .as_ref()
            .is_some_and(|mixer| mixer.fader(channel).is_some())
    };
    assert!(has_fader(OutputChannel::Music));
    assert!(!has_fader(OutputChannel::Game));
    Ok(())
}

#[test]
fn a_status_without_a_device_has_no_mixer() -> serde_json::Result<()> {
    assert_eq!(mixer(json!({ "mixers": {} }))?, None);
    Ok(())
}

#[test]
fn a_fader_muted_for_some_outputs_is_still_heard() -> serde_json::Result<()> {
    assert_eq!(music_is_muted("All", "MutedToX")?, Some(true));
    assert_eq!(music_is_muted("All", "MutedToAll")?, Some(true));
    assert_eq!(music_is_muted("ToStream", "MutedToAll")?, Some(true));
    assert_eq!(music_is_muted("ToStream", "MutedToX")?, Some(false));
    assert_eq!(music_is_muted("All", "Unmuted")?, Some(false));
    Ok(())
}

#[test]
fn requests_have_the_form_the_daemon_reads() -> serde_json::Result<()> {
    let written = |data| serde_json::to_value(Request { id: 7, data });
    assert_eq!(
        written(DaemonRequest::GetStatus)?,
        json!({ "id": 7, "data": "GetStatus" })
    );
    let change = MixerChange::SetVolume(OutputChannel::Music, 181);
    assert_eq!(
        written(DaemonRequest::Command("S1".to_owned(), change))?,
        json!({ "id": 7, "data": { "Command": ["S1", { "SetVolume": ["Music", 181] }] } })
    );
    let change = MixerChange::SetFaderMuteState(FaderName::C, MuteState::MutedToX);
    assert_eq!(
        written(DaemonRequest::Command("S1".to_owned(), change))?,
        json!({ "id": 7, "data": { "Command": ["S1", { "SetFaderMuteState": ["C", "MutedToX"] }] } })
    );
    Ok(())
}

#[test]
fn a_patch_changes_the_status_it_belongs_to() -> Result<(), Box<dyn std::error::Error>> {
    let pushed = json!({
        "id": u64::MAX,
        "data": { "Patch": [{
            "op": "replace", "path": "/mixers/S200000000CQK/levels/volumes/Music", "value": 168
        }] }
    });
    let response: Response = serde_json::from_value(pushed)?;
    let DaemonResponse::Patch(patch) = response.data else {
        return Err("the daemon pushed a patch".into());
    };
    let mut patched = status(181, "All", "Unmuted");
    json_patch::patch(&mut patched, &patch)?;
    let volume = mixer(patched)?.map(|mixer| mixer.volume(OutputChannel::Music));
    assert_eq!(volume, Some(168));
    Ok(())
}
