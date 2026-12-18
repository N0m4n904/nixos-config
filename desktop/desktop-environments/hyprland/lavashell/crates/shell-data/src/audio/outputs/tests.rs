// SPDX-License-Identifier: GPL-3.0-only
use super::{
    App, AppId, OutputId, ServerReading, SinkInputReading, SinkReading, Snapshot, arrange,
};

const ANALOG: &str = "alsa_output.pci-0000_0e_00.4.analog-stereo";
const HEADPHONES: &str = "bluez_output.38_18_4C_1A_2B_3C.1";

fn sink(id: u32, name: &str, description: Option<&str>) -> SinkReading {
    SinkReading {
        id: OutputId(id),
        name: Some(name.to_owned()),
        description: description.map(str::to_owned),
    }
}

fn input(id: u32, name: &str, muted: bool, sink: u32) -> SinkInputReading {
    SinkInputReading {
        app: App {
            id: AppId(id),
            name: Some(name.to_owned()),
            muted,
        },
        sink: OutputId(sink),
    }
}

#[test]
fn each_output_lists_the_apps_playing_on_it_in_index_order() {
    let outputs = arrange(
        Some(ANALOG),
        vec![
            sink(61, HEADPHONES, Some("Sony WH-1000XM4")),
            sink(
                48,
                ANALOG,
                Some("Starship/Matisse HD Audio Controller Analog Stereo"),
            ),
        ],
        vec![
            input(112, "Spotify", false, 48),
            input(130, "Discord", true, 61),
            input(97, "Firefox", false, 48),
        ],
    );
    let shown: Vec<_> = (outputs.iter())
        .map(|output| {
            let apps: Vec<_> = (output.apps.iter())
                .map(|app| (app.name.as_deref(), app.muted))
                .collect();
            (output.name.as_deref(), output.default, apps)
        })
        .collect();
    assert_eq!(
        shown,
        vec![
            (
                Some("Starship/Matisse HD Audio Controller Analog Stereo"),
                true,
                vec![(Some("Firefox"), false), (Some("Spotify"), false)],
            ),
            (
                Some("Sony WH-1000XM4"),
                false,
                vec![(Some("Discord"), true)],
            ),
        ]
    );
}

#[test]
fn an_output_without_a_description_shows_its_name() {
    let outputs = arrange(None, vec![sink(48, ANALOG, None)], Vec::new());
    assert_eq!(outputs[0].name.as_deref(), Some(ANALOG));
    assert!(!outputs[0].default);
}

#[test]
fn an_output_without_a_name_is_never_the_default() {
    let nameless = SinkReading {
        id: OutputId(48),
        name: None,
        description: None,
    };
    let outputs = arrange(None, vec![nameless], Vec::new());
    assert_eq!(outputs[0].name, None);
    assert!(!outputs[0].default);
}

#[test]
fn a_snapshot_reports_only_once_all_three_replies_arrived() {
    let mut snapshot = Snapshot {
        server: Some(ServerReading {
            default_sink: Some(ANALOG.to_owned()),
        }),
        sinks: Some(vec![sink(48, ANALOG, None)]),
        ..Snapshot::default()
    };
    assert_eq!(snapshot.take_complete(), None);
    snapshot.inputs = Some(vec![input(97, "Firefox", false, 48)]);
    let outputs = snapshot.take_complete();
    assert_eq!(outputs.map(|outputs| outputs.len()), Some(1));
    assert_eq!(snapshot.take_complete(), None);
}
