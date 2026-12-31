// SPDX-License-Identifier: GPL-3.0-only
use super::OutputChannel;

fn channel_of(device: &str) -> Option<OutputChannel> {
    OutputChannel::of_sink(&format!(
        "alsa_output.usb-TC-Helicon_GoXLR-00.HiFi__{device}__sink"
    ))
}

#[test]
fn every_goxlr_sink_belongs_to_its_channel() {
    assert_eq!(channel_of("Speaker"), Some(OutputChannel::System));
    assert_eq!(channel_of("Line1"), Some(OutputChannel::Game));
    assert_eq!(channel_of("Line2"), Some(OutputChannel::Music));
    assert_eq!(channel_of("Line3"), Some(OutputChannel::Sample));
    assert_eq!(channel_of("Headphones"), Some(OutputChannel::Chat));
}

#[test]
fn other_sinks_belong_to_no_channel() {
    assert_eq!(channel_of("Line9"), None);
    assert_eq!(
        OutputChannel::of_sink("alsa_output.usb-Generic_USB_Audio-00.HiFi__Speaker__sink"),
        None
    );
}
