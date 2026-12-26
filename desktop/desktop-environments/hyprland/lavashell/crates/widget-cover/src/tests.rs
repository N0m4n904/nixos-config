// SPDX-License-Identifier: GPL-3.0-only
use super::WindowAreas;
use hyprland_ipc::{Client, Monitor};
use lavashell::prelude::{Dp, Rect};

const MONITORS: &str = r#"[
{ "id": 0, "name": "DP-1", "description": "", "model": "", "x": 0, "y": 180, "width": 1920,
  "height": 1080, "scale": 1.0, "transform": 0, "focused": false,
  "activeWorkspace": { "id": 1, "name": "1" } },
{ "id": 1, "name": "DP-2", "description": "", "model": "", "x": 1920, "y": 0, "width": 3440,
  "height": 1440, "scale": 1.0, "transform": 0, "focused": true,
  "activeWorkspace": { "id": 2, "name": "2" } }
]"#;

fn client(workspace: &str, at: [i32; 2]) -> String {
    let [x, y] = at;
    format!(
        r#"{{ "address": "0x5d9cc9cf1200", "class": "foot", "title": "", "monitor": 1,
        "workspace": {workspace}, "at": [{x}, {y}], "size": [400, 300], "fullscreen": 0,
        "focusHistoryID": 0 }}"#
    )
}

fn areas(clients: &[String]) -> Result<WindowAreas, serde_json::Error> {
    let monitors: Vec<Monitor> = serde_json::from_str(MONITORS)?;
    let clients: Vec<Client> = serde_json::from_str(&format!("[{}]", clients.join(",")))?;
    Ok(WindowAreas::of(&monitors, &clients))
}

fn bottom_left(height: f64) -> Rect {
    Rect::new(
        Dp::new(64.0),
        Dp::new(height - 164.0),
        Dp::new(156.0),
        Dp::new(108.0),
    )
}

#[test]
fn a_window_covers_the_widget_it_lies_on_and_only_on_its_monitor() -> Result<(), serde_json::Error>
{
    let shown = r#"{ "type": "normal", "id": 2, "name": "2" }"#;
    let areas = areas(&[client(shown, [1950, 1200])])?;
    assert!(areas.cover("DP-2", bottom_left(1440.0)));
    assert!(!areas.cover("DP-1", bottom_left(1080.0)));
    Ok(())
}

#[test]
fn a_window_reaching_over_from_the_next_monitor_covers_too() -> Result<(), serde_json::Error> {
    let shown = r#"{ "type": "normal", "id": 1, "name": "1" }"#;
    let areas = areas(&[client(shown, [1700, 1250])])?;
    assert!(areas.cover("DP-2", bottom_left(1440.0)));
    Ok(())
}

#[test]
fn windows_nobody_sees_cover_nothing() -> Result<(), serde_json::Error> {
    let minimized = r#"{ "type": "special", "name": "special:minimized" }"#;
    let elsewhere = r#"{ "type": "normal", "id": 7, "name": "7" }"#;
    let hidden = [
        client(minimized, [1950, 1200]),
        client(elsewhere, [1950, 1200]),
    ];
    assert!(!areas(&hidden)?.cover("DP-2", bottom_left(1440.0)));
    Ok(())
}
