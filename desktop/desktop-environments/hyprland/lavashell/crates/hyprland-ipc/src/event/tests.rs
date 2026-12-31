// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::WindowAddressRefusal;

#[derive(Debug, thiserror::Error)]
enum EventTestFailure {
    #[error(transparent)]
    Event(#[from] EventRefusal),
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
}

fn terminal() -> Result<WindowAddress, WindowAddressRefusal> {
    "0x5d9cc9cf1200".parse()
}

#[test]
fn an_opened_window_is_read_by_its_address_alone() -> Result<(), EventTestFailure> {
    let line = "openwindow>>5d9cc9cf1200,2,org.gnome.Terminal,noah@triceratops: ~/Documents, NIX";
    assert_eq!(
        WindowEvent::parse(line)?,
        Some(WindowEvent::Opened(terminal()?))
    );
    Ok(())
}

#[test]
fn a_closed_window_is_read_by_its_address() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("closewindow>>5d9cc9cf1200")?,
        Some(WindowEvent::Closed(terminal()?))
    );
    Ok(())
}

#[test]
fn a_new_title_keeps_every_comma_after_the_address() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("windowtitlev2>>5d9cc9cf1200,vim: a, b, c")?,
        Some(WindowEvent::Retitled {
            address: terminal()?,
            title: "vim: a, b, c".to_owned(),
        })
    );
    Ok(())
}

#[test]
fn events_about_other_things_are_skipped() -> Result<(), EventRefusal> {
    assert_eq!(WindowEvent::parse("focusedmon>>DP-2,2")?, None);
    assert_eq!(WindowEvent::parse("submap>>resize")?, None);
    Ok(())
}

#[test]
fn a_line_that_breaks_the_event_format_is_refused() {
    assert!(matches!(
        WindowEvent::parse("closewindow 5d9cc9cf1200"),
        Err(EventRefusal::NoSeparator(_))
    ));
    assert!(matches!(
        WindowEvent::parse("windowtitlev2>>5d9cc9cf1200"),
        Err(EventRefusal::MissingField {
            event: RETITLED,
            ..
        })
    ));
    assert!(matches!(
        WindowEvent::parse("closewindow>>0x5d9cc9cf1200"),
        Err(EventRefusal::Address { event: CLOSED, .. })
    ));
}

#[test]
fn a_new_frame_mode_is_read_with_the_window_it_belongs_to() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("framemode>>5d9cc9cf1200,grip")?,
        Some(WindowEvent::Reframed {
            address: terminal()?,
            mode: FrameMode::Grip,
        })
    );
    Ok(())
}

#[test]
fn a_frame_mode_the_plugin_does_not_know_is_refused() {
    assert!(matches!(
        WindowEvent::parse("framemode>>5d9cc9cf1200,glass"),
        Err(EventRefusal::FrameMode {
            event: REFRAMED,
            ..
        })
    ));
}

#[test]
fn a_bar_opening_is_read_with_the_window_it_belongs_to() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("framebaropening>>5d9cc9cf1200,down")?,
        Some(WindowEvent::BarOpening {
            address: terminal()?,
            opening: BarOpening::Downward,
        })
    );
    Ok(())
}

#[test]
fn a_bar_opening_the_plugin_does_not_know_is_refused() {
    assert!(matches!(
        WindowEvent::parse("framebaropening>>5d9cc9cf1200,sideways"),
        Err(EventRefusal::BarOpening {
            event: BAR_OPENING,
            ..
        })
    ));
}

#[test]
fn a_new_placement_is_read_with_the_window_it_belongs_to() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("frameplacement>>5d9cc9cf1200,maximized")?,
        Some(WindowEvent::Placed {
            address: terminal()?,
            placement: Placement::Maximized,
        })
    );
    Ok(())
}

#[test]
fn a_placement_the_plugin_does_not_know_is_refused() {
    assert!(matches!(
        WindowEvent::parse("frameplacement>>5d9cc9cf1200,top"),
        Err(EventRefusal::Placement { event: PLACED, .. })
    ));
}

#[test]
fn a_moved_window_is_read_by_its_address() -> Result<(), EventTestFailure> {
    assert_eq!(
        WindowEvent::parse("movewindowv2>>5d9cc9cf1200,-98,special:minimized")?,
        Some(WindowEvent::Moved(terminal()?))
    );
    Ok(())
}

#[test]
fn focus_fullscreen_and_shown_workspace_changes_are_read_without_their_details()
-> Result<(), EventRefusal> {
    let lines = [
        "activewindowv2>>5d9cc9cf1200",
        "activewindowv2>>",
        "fullscreen>>1",
        "workspacev2>>2,2",
    ];
    let events = lines
        .iter()
        .map(|line| WindowEvent::parse(line))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        events,
        [
            Some(WindowEvent::Focused),
            Some(WindowEvent::Focused),
            Some(WindowEvent::FullscreenChanged),
            Some(WindowEvent::WorkspaceShown),
        ]
    );
    Ok(())
}

#[test]
fn a_focused_monitor_is_read_by_its_name() -> Result<(), EventRefusal> {
    assert_eq!(
        WindowEvent::parse("focusedmonv2>>DP-2,2")?,
        Some(WindowEvent::MonitorFocused("DP-2".to_owned()))
    );
    Ok(())
}

#[test]
fn an_added_or_removed_monitor_changes_the_monitors() -> Result<(), EventRefusal> {
    for line in [
        "monitoraddedv2>>3,DP-3,Dell Inc. DELL U2419H",
        "monitorremovedv2>>3,DP-3,Dell Inc. DELL U2419H",
    ] {
        assert_eq!(
            WindowEvent::parse(line)?,
            Some(WindowEvent::MonitorsChanged)
        );
    }
    assert_eq!(WindowEvent::parse("monitoradded>>DP-3")?, None);
    Ok(())
}

#[test]
fn a_changed_monitor_layout_changes_the_monitors() -> Result<(), EventRefusal> {
    assert_eq!(
        WindowEvent::parse(&format!("custom>>{MONITOR_LAYOUT_CHANGED}"))?,
        Some(WindowEvent::MonitorsChanged)
    );
    Ok(())
}

#[test]
fn only_the_overview_custom_event_is_read() -> Result<(), EventRefusal> {
    assert_eq!(
        WindowEvent::parse(&format!("custom>>{OVERVIEW_TOGGLED}"))?,
        Some(WindowEvent::OverviewToggled)
    );
    assert_eq!(WindowEvent::parse("custom>>screenshot")?, None);
    Ok(())
}

#[test]
fn an_announced_wallpaper_change_is_read() -> Result<(), EventRefusal> {
    assert_eq!(
        WindowEvent::parse("custom>>wallpaper-changed")?,
        Some(WindowEvent::WallpaperChanged)
    );
    Ok(())
}

#[test]
fn an_announced_desktop_visibility_change_is_read() -> Result<(), EventRefusal> {
    assert_eq!(
        WindowEvent::parse("custom>>desktop-visibility-changed")?,
        Some(WindowEvent::DesktopVisibilityChanged)
    );
    Ok(())
}

#[test]
fn a_pressed_volume_key_is_read() -> Result<(), EventRefusal> {
    for (event, key) in [
        (env!("HYPRLAND_VOLUME_RAISE_EVENT"), VolumeKey::Raise),
        (env!("HYPRLAND_VOLUME_LOWER_EVENT"), VolumeKey::Lower),
        (env!("HYPRLAND_VOLUME_MUTE_EVENT"), VolumeKey::Mute),
    ] {
        assert_eq!(
            WindowEvent::parse(&format!("custom>>{event}"))?,
            Some(WindowEvent::VolumeKeyPressed(key))
        );
    }
    Ok(())
}
