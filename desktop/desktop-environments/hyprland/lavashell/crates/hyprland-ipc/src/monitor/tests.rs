// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const ULTRAWIDE: &str = r#"[{
    "id": 1,
    "name": "DP-2",
    "description": "Dell Inc. Dell AW3423DW #GTIYMxgwABhF",
    "make": "Dell Inc.",
    "model": "Dell AW3423DW",
    "width": 3440,
    "height": 1440,
    "x": 1920,
    "y": 0,
    "scale": 1.00,
    "transform": 0,
    "activeWorkspace": { "address": "2", "id": 2, "type": "normal", "name": "2" },
    "specialWorkspace": { "address": "", "type": "", "name": "" },
    "focused": true
}]"#;

fn layout(width: u32, height: u32, scale: f64, transform: u8) -> MonitorLayout {
    MonitorLayout {
        x: 0,
        y: 0,
        width,
        height,
        scale,
        transform,
    }
}

fn ultrawide() -> Monitor {
    Monitor {
        id: MonitorId(1),
        name: "DP-2".to_owned(),
        description: "Dell Inc. Dell AW3423DW #GTIYMxgwABhF".to_owned(),
        model: "Dell AW3423DW".to_owned(),
        layout: MonitorLayout {
            x: 1920,
            ..layout(3440, 1440, 1.0, 0)
        },
        active_workspace: NormalWorkspace {
            id: 2,
            name: "2".to_owned(),
        },
        focused: true,
    }
}

#[test]
fn a_monitor_keeps_its_identity_layout_shown_workspace_and_focus() -> Result<(), RequestError> {
    assert_eq!(Monitor::list_from_json(ULTRAWIDE)?, [ultrawide()]);
    Ok(())
}

#[test]
fn a_monitor_without_a_shown_workspace_makes_the_list_unreadable() {
    let broken = r#"[{ "description": "Dell" }]"#;
    assert!(matches!(
        Monitor::list_from_json(broken),
        Err(RequestError::Monitors(_))
    ));
}

#[test]
fn a_monitor_is_named_by_its_model_and_by_its_connector_without_one() {
    let mut monitor = ultrawide();
    assert_eq!(monitor.display_name(), "Dell AW3423DW");
    monitor.model.clear();
    assert_eq!(monitor.display_name(), "DP-2");
}

#[test]
fn a_scaled_monitor_lays_out_fewer_logical_pixels_than_it_shows() {
    assert_eq!(
        layout(3840, 2160, 1.5, 0).logical_size(),
        LayoutSize {
            width: 2560.0,
            height: 1440.0,
        }
    );
}

#[test]
fn a_monitor_turned_sideways_swaps_its_width_and_height() {
    let turned = layout(1920, 1080, 1.0, 1);
    assert_eq!(
        turned.pixel_size(),
        WindowSize {
            width: 1080,
            height: 1920,
        }
    );
    assert_eq!(layout(1920, 1080, 1.0, 2).pixel_size().width, 1920);
}
