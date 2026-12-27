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
        clock_covered: false,
        widgets_hidden: false,
    })
}

#[test]
fn maximized_and_snapped_windows_lie_beneath_the_dock_but_only_maximized_ones_open_the_whole_bar()
-> TestResult {
    for (placement, beneath_dock, reach) in [
        (Placement::Free, false, BarReach::RightPart),
        (Placement::SnappedLeft, true, BarReach::RightPart),
        (Placement::SnappedRight, true, BarReach::RightPart),
        (Placement::Maximized, true, BarReach::Whole),
    ] {
        let shown = windows(SHOWN, placement, Fullscreen::Off)?;
        assert_eq!(shown.has_window_beneath_dock(), beneath_dock);
        assert_eq!(shown.bar_reach(), reach);
    }
    Ok(())
}

#[test]
fn a_fullscreen_window_counts_like_a_maximized_one() -> TestResult {
    let shown = windows(SHOWN, Placement::Free, Fullscreen::On)?;
    assert!(shown.has_window_beneath_dock());
    assert_eq!(shown.bar_reach(), BarReach::Whole);
    Ok(())
}

#[test]
fn windows_on_a_hidden_workspace_count_for_nothing() -> TestResult {
    let hidden = windows(HIDDEN, Placement::Maximized, Fullscreen::On)?;
    assert!(!hidden.has_window_beneath_dock());
    assert_eq!(hidden.bar_reach(), BarReach::RightPart);
    Ok(())
}

#[test]
fn a_covered_clock_opens_the_bar_up_to_the_clock_unless_a_window_is_maximized() -> TestResult {
    for (placement, reach) in [
        (Placement::Free, BarReach::Clock),
        (Placement::SnappedLeft, BarReach::Clock),
        (Placement::Maximized, BarReach::Whole),
    ] {
        let covering = MainMonitorWindows {
            clock_covered: true,
            ..windows(SHOWN, placement, Fullscreen::Off)?
        };
        assert_eq!(covering.bar_reach(), reach);
    }
    Ok(())
}

#[test]
fn hidden_widgets_open_the_whole_bar_without_moving_the_dock() -> TestResult {
    let without_widgets = MainMonitorWindows {
        widgets_hidden: true,
        ..windows(SHOWN, Placement::Free, Fullscreen::Off)?
    };
    assert_eq!(without_widgets.bar_reach(), BarReach::Whole);
    assert!(!without_widgets.has_window_beneath_dock());
    Ok(())
}
