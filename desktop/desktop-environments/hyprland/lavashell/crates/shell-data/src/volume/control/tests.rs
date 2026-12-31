// SPDX-License-Identifier: GPL-3.0-only
use super::{Effect, VolumeControl};
use crate::audio::{AudioCommand, DefaultOutput};
use crate::goxlr::fixtures::{mixer, with_chat_at};
use crate::goxlr::{Mixer, MixerChange, OutputChannel};
use crate::quantity::Fraction;
use crate::volume::{DefaultVolume, Volume, VolumeCommand, VolumeReading, VolumeStep};

const NO_CHANGES: [&Effect; 0] = [];
const LOUDER: VolumeCommand = VolumeCommand::Step(VolumeStep::Up);
const QUIETER: VolumeCommand = VolumeCommand::Step(VolumeStep::Down);

fn output(sink: &str, percent: u32) -> DefaultOutput {
    DefaultOutput {
        sink: Some(sink.to_owned()),
        description: Some("USB Audio Speakers".to_owned()),
        volume: Volume::of(percent, 100, false),
    }
}

fn goxlr_sink(device: &str) -> DefaultOutput {
    let sink = format!("alsa_output.usb-TC-Helicon_GoXLR-00.HiFi__{device}__sink");
    output(&sink, 100)
}

fn music_control(mixer: &Mixer) -> VolumeControl {
    let mut control = VolumeControl::default();
    let first = control.take_output(Some(goxlr_sink("Line2")));
    assert!(!wants_popup(&first));
    let connected = control.take_mixer(Some(mixer.clone()));
    assert!(!wants_popup(&connected));
    control
}

fn wants_popup(effects: &[Effect]) -> bool {
    effects.contains(&Effect::Report(VolumeReading::PopupWanted))
}

fn shown(effects: &[Effect]) -> Option<&DefaultVolume> {
    effects.iter().find_map(|effect| match effect {
        Effect::Report(VolumeReading::Volume(volume)) => volume.as_ref(),
        _ => None,
    })
}

fn shown_percent(effects: &[Effect]) -> Option<String> {
    let volume = shown(effects)?.volume()?;
    Some(format!("{:.0}", volume.percent()))
}

fn is_muted(effects: &[Effect]) -> Option<bool> {
    Some(shown(effects)?.volume()?.muted)
}

fn changes(effects: &[Effect]) -> Vec<&Effect> {
    (effects.iter())
        .filter(|effect| !matches!(effect, Effect::Report(_)))
        .collect()
}

fn setting_music(mixer: &Mixer, volume: u8) -> Effect {
    let change = MixerChange::SetVolume(OutputChannel::Music, volume);
    Effect::Goxlr(mixer.command(change))
}

fn muting_music(mixer: &Mixer, muted: bool) -> Option<Effect> {
    let fader = mixer.fader(OutputChannel::Music)?;
    Some(Effect::Goxlr(mixer.command(fader.muting(muted))))
}

#[test]
fn a_volume_key_moves_the_channel_of_the_goxlr() {
    let mixer = mixer(194, false);
    let effects = music_control(&mixer).obey(QUIETER);
    assert_eq!(changes(&effects), [&setting_music(&mixer, 181)]);
    assert_eq!(shown_percent(&effects).as_deref(), Some("71"));
    assert!(wants_popup(&effects));
}

#[test]
fn a_held_key_steps_on_before_the_goxlr_confirms() {
    let mixer = mixer(194, false);
    let mut control = music_control(&mixer);
    let percents = [QUIETER, QUIETER, QUIETER, LOUDER].map(|key| {
        let effects = control.obey(key);
        shown_percent(&effects)
    });
    let expected = ["71", "66", "61", "66"].map(|percent| Some(percent.to_owned()));
    assert_eq!(percents, expected);
}

#[test]
fn the_volume_ends_at_nothing_and_at_full() {
    let loud = mixer(250, false);
    let effects = music_control(&loud).obey(LOUDER);
    assert_eq!(changes(&effects), [&setting_music(&loud, 255)]);
    let quiet = mixer(5, false);
    let effects = music_control(&quiet).obey(QUIETER);
    assert_eq!(changes(&effects), [&setting_music(&quiet, 0)]);
}

#[test]
fn a_volume_key_changes_the_computer_for_other_outputs() {
    let mut control = VolumeControl::default();
    drop(control.take_output(Some(output("alsa_output.usb-Speakers", 45))));
    assert!(!control.needs_goxlr());
    let effects = control.obey(LOUDER);
    let change =
        Fraction::of(50, 100).map(|share| Effect::Computer(AudioCommand::SetVolume(share)));
    assert_eq!(changes(&effects), change.iter().collect::<Vec<_>>());
    assert_eq!(shown_percent(&effects).as_deref(), Some("50"));
    assert!(wants_popup(&effects));
}

#[test]
fn nothing_changes_without_the_goxlr_and_the_popup_says_so() {
    let mut control = VolumeControl::default();
    drop(control.take_output(Some(goxlr_sink("Line2"))));
    for command in [LOUDER, QUIETER, VolumeCommand::ToggleMute] {
        let effects = control.obey(command);
        assert_eq!(changes(&effects), NO_CHANGES);
        assert_eq!(shown(&effects), Some(&DefaultVolume::GoxlrNotConnected));
        assert!(wants_popup(&effects));
    }
}

#[test]
fn a_goxlr_that_comes_back_opens_no_popup() {
    let mut control = music_control(&mixer(196, false));
    let lost = control.take_mixer(None);
    assert_eq!(shown(&lost), Some(&DefaultVolume::GoxlrNotConnected));
    assert!(!wants_popup(&lost));
    assert!(!wants_popup(&control.take_mixer(Some(mixer(100, false)))));
    assert!(!wants_popup(&control.take_mixer(Some(mixer(99, false)))));
}

#[test]
fn only_the_fader_of_the_default_output_opens_the_popup() {
    let first = mixer(196, false);
    let mut control = music_control(&first);
    let chat = with_chat_at(first, 20);
    assert!(!wants_popup(&control.take_mixer(Some(chat))));
    let effects = control.take_mixer(Some(mixer(128, false)));
    assert!(wants_popup(&effects));
    assert_eq!(shown_percent(&effects).as_deref(), Some("50"));
}

#[test]
fn the_slider_moves_the_fader_without_a_popup() {
    let first = mixer(196, false);
    let mut control = music_control(&first);
    let effects: Vec<Effect> = (Fraction::of(1, 2).into_iter())
        .flat_map(|half| control.obey(VolumeCommand::Set(half)))
        .collect();
    assert_eq!(changes(&effects), [&setting_music(&first, 127)]);
    assert!(!wants_popup(&effects));
    assert!(!wants_popup(&control.take_mixer(Some(mixer(127, false)))));
}

#[test]
fn muting_goes_through_the_fader_and_shows_once_it_is_muted() {
    let loud = mixer(196, false);
    let mut control = music_control(&loud);
    let effects = control.obey(VolumeCommand::ToggleMute);
    assert_eq!(effects, Vec::from_iter(muting_music(&loud, true)));
    let effects = control.take_mixer(Some(mixer(0, true)));
    assert!(wants_popup(&effects));
    assert_eq!(is_muted(&effects), Some(true));
    let effects = control.obey(VolumeCommand::ToggleMute);
    assert_eq!(effects, Vec::from_iter(muting_music(&loud, false)));
}

#[test]
fn a_volume_key_leaves_a_muted_fader_alone() {
    let effects = music_control(&mixer(0, true)).obey(LOUDER);
    assert_eq!(changes(&effects), NO_CHANGES);
    assert_eq!(is_muted(&effects), Some(true));
    assert!(wants_popup(&effects));
}

#[test]
fn a_channel_without_a_fader_is_muted_by_the_computer() {
    let mixer = mixer(196, false);
    let mut control = music_control(&mixer);
    drop(control.take_output(Some(goxlr_sink("Line1"))));
    let effects = control.obey(VolumeCommand::ToggleMute);
    let muting = Effect::Computer(AudioCommand::SetMuted(true));
    assert_eq!(changes(&effects), [&muting]);
    assert_eq!(is_muted(&effects), Some(true));
    assert!(wants_popup(&effects));
}

#[test]
fn a_changed_default_output_opens_no_popup() {
    let mut control = music_control(&mixer(196, false));
    let effects = control.take_output(Some(goxlr_sink("Headphones")));
    assert_eq!(shown_percent(&effects).as_deref(), Some("55"));
    assert!(!wants_popup(&effects));
}

#[test]
fn a_refused_change_shows_the_volume_the_goxlr_kept() {
    let mut control = music_control(&mixer(196, false));
    drop(control.obey(QUIETER));
    let effects = control.forget_unconfirmed();
    assert_eq!(shown_percent(&effects).as_deref(), Some("77"));
    assert!(!wants_popup(&effects));
}
