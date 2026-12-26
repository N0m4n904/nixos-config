// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::{LayoutPosition, MonitorId, WindowAddressRefusal, WindowSize};

type TestResult = Result<(), WindowAddressRefusal>;

const SHOWN: i64 = 2;
const HIDDEN: i64 = 1;

fn workspace(id: i64) -> NormalWorkspace {
    NormalWorkspace {
        id,
        name: id.to_string(),
    }
}

fn windows(
    on_workspace: i64,
    placement: Placement,
    fullscreen: Fullscreen,
) -> Result<MainMonitorWindows, WindowAddressRefusal> {
    let address = "0x5d9cc9cf1200".parse()?;
    Ok(MainMonitorWindows {
        clients: vec![Client {
            address,
            class: "zen-beta".to_owned(),
            title: "Zen Browser".to_owned(),
            workspace: Workspace::Normal(workspace(on_workspace)),
            monitor: MonitorId(0),
            at: LayoutPosition { x: 0, y: 0 },
            size: WindowSize {
                width: 1280,
                height: 720,
            },
            fullscreen,
            focus_history: 0,
        }],
        placements: vec![WindowPlacement { address, placement }],
        shown_workspace: Some(workspace(SHOWN)),
    })
}

#[test]
fn maximized_and_snapped_windows_lie_beneath_the_dock_but_only_maximized_ones_open_the_bar()
-> TestResult {
    for (placement, beneath_dock, maximized) in [
        (Placement::Free, false, false),
        (Placement::SnappedLeft, true, false),
        (Placement::SnappedRight, true, false),
        (Placement::Maximized, true, true),
    ] {
        let shown = windows(SHOWN, placement, Fullscreen::Off)?;
        assert_eq!(shown.has_window_beneath_dock(), beneath_dock);
        assert_eq!(shown.has_maximized_window(), maximized);
    }
    Ok(())
}

#[test]
fn a_fullscreen_window_counts_like_a_maximized_one() -> TestResult {
    let shown = windows(SHOWN, Placement::Free, Fullscreen::On)?;
    assert!(shown.has_window_beneath_dock());
    assert!(shown.has_maximized_window());
    Ok(())
}

#[test]
fn windows_on_a_hidden_workspace_count_for_nothing() -> TestResult {
    let hidden = windows(HIDDEN, Placement::Maximized, Fullscreen::On)?;
    assert!(!hidden.has_window_beneath_dock());
    assert!(!hidden.has_maximized_window());
    Ok(())
}
