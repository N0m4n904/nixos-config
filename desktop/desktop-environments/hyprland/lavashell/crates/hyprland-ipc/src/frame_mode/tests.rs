// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::WindowAddressRefusal;

#[derive(Debug, thiserror::Error)]
enum FrameModeTestFailure {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
}

#[test]
fn every_window_keeps_the_frame_mode_the_plugin_gave_it() -> Result<(), FrameModeTestFailure> {
    let json = r#"[
        {"address": "0x5d9cc9cf1200", "mode": "lens"},
        {"address": "0x5d9cc9e04a80", "mode": "grip"},
        {"address": "0x5d9cc9e1b3c0", "mode": "none"}
    ]"#;
    assert_eq!(
        WindowFrameMode::list_from_json(json)?,
        [
            WindowFrameMode {
                address: "0x5d9cc9cf1200".parse()?,
                mode: FrameMode::Lens,
            },
            WindowFrameMode {
                address: "0x5d9cc9e04a80".parse()?,
                mode: FrameMode::Grip,
            },
            WindowFrameMode {
                address: "0x5d9cc9e1b3c0".parse()?,
                mode: FrameMode::None,
            },
        ]
    );
    Ok(())
}

#[test]
fn a_mode_the_plugin_does_not_know_makes_the_list_unreadable() {
    let json = r#"[{"address": "0x5d9cc9cf1200", "mode": "Lens"}]"#;
    assert!(matches!(
        WindowFrameMode::list_from_json(json),
        Err(RequestError::FrameModes(_))
    ));
}

#[test]
fn an_answer_that_is_no_list_is_refused() {
    assert!(matches!(
        WindowFrameMode::list_from_json("unknown request"),
        Err(RequestError::FrameModes(_))
    ));
}
