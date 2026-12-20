// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::WindowAddressRefusal;

#[derive(Debug, thiserror::Error)]
enum PlacementTestFailure {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
}

#[test]
fn every_window_keeps_the_placement_the_plugin_gave_it() -> Result<(), PlacementTestFailure> {
    let json = r#"[
        {"address": "0x5d9cc9cf1200", "placement": "free"},
        {"address": "0x5d9cc9e04a80", "placement": "maximized"},
        {"address": "0x5d9cc9e1b3c0", "placement": "left"},
        {"address": "0x5d9cc9f0e300", "placement": "right"}
    ]"#;
    assert_eq!(
        WindowPlacement::list_from_json(json)?,
        [
            WindowPlacement {
                address: "0x5d9cc9cf1200".parse()?,
                placement: Placement::Free,
            },
            WindowPlacement {
                address: "0x5d9cc9e04a80".parse()?,
                placement: Placement::Maximized,
            },
            WindowPlacement {
                address: "0x5d9cc9e1b3c0".parse()?,
                placement: Placement::SnappedLeft,
            },
            WindowPlacement {
                address: "0x5d9cc9f0e300".parse()?,
                placement: Placement::SnappedRight,
            },
        ]
    );
    Ok(())
}

#[test]
fn a_placement_the_plugin_does_not_know_makes_the_list_unreadable() {
    let json = r#"[{"address": "0x5d9cc9cf1200", "placement": "top"}]"#;
    assert!(matches!(
        WindowPlacement::list_from_json(json),
        Err(RequestError::Placements(_))
    ));
}
