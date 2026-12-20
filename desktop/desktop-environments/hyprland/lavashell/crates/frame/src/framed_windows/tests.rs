// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::{Fullscreen, LayoutPosition, MonitorId, NormalWorkspace, WindowSize, Workspace};

type TestResult = Result<(), hyprland_ipc::WindowAddressRefusal>;

const TERMINAL: &str = "0x5d9cc9cf1200";
const BROWSER: &str = "0x5d9cc9e04a80";
const FILES: &str = "0x5d9cc9e1b3c0";

fn client(address: &str, title: &str) -> Result<Client, hyprland_ipc::WindowAddressRefusal> {
    window(address, "org.gnome.Terminal", title)
}

fn window(
    address: &str,
    class: &str,
    title: &str,
) -> Result<Client, hyprland_ipc::WindowAddressRefusal> {
    Ok(Client {
        address: address.parse()?,
        class: class.to_owned(),
        title: title.to_owned(),
        workspace: Workspace::Normal(NormalWorkspace {
            id: 1,
            name: "1".to_owned(),
        }),
        monitor: MonitorId(0),
        at: LayoutPosition { x: 0, y: 0 },
        size: WindowSize {
            width: 1280,
            height: 720,
        },
        fullscreen: Fullscreen::Off,
        focus_history: 0,
    })
}

fn framed(
    address: &str,
    mode: FrameMode,
) -> Result<WindowFrameMode, hyprland_ipc::WindowAddressRefusal> {
    Ok(WindowFrameMode {
        address: address.parse()?,
        mode,
    })
}

#[test]
fn a_title_bar_window_gets_no_title_bar_of_its_own() -> TestResult {
    let bar = window("0x5d9cc9f0e300", FRAME_APP_ID, TERMINAL)?;
    let windows = FramedWindows::listed(
        vec![client(TERMINAL, "bash")?, bar],
        vec![
            framed(TERMINAL, FrameMode::Lens)?,
            framed("0x5d9cc9f0e300", FrameMode::Lens)?,
        ],
    );
    assert_eq!(windows.addresses(), BTreeSet::from([TERMINAL.parse()?]));
    Ok(())
}

#[test]
fn windows_with_the_lens_or_the_grip_are_framed_under_their_title() -> TestResult {
    let windows = FramedWindows::listed(
        vec![
            client(TERMINAL, "noah@triceratops: ~/Documents")?,
            client(BROWSER, "Hyprland Wiki — Zen Browser")?,
        ],
        vec![
            framed(TERMINAL, FrameMode::Lens)?,
            framed(BROWSER, FrameMode::Grip)?,
        ],
    );
    let terminal = TERMINAL.parse()?;
    let browser = BROWSER.parse()?;
    assert_eq!(windows.addresses(), BTreeSet::from([terminal, browser]));
    assert_eq!(
        windows.title(terminal),
        Some("noah@triceratops: ~/Documents")
    );
    assert_eq!(windows.mode(browser), Some(FrameMode::Grip));
    Ok(())
}

#[test]
fn a_window_without_a_frame_gets_no_title_bar() -> TestResult {
    let windows = FramedWindows::listed(
        vec![client(FILES, "Downloads")?],
        vec![framed(FILES, FrameMode::None)?],
    );
    assert_eq!(windows.addresses(), BTreeSet::new());
    Ok(())
}

#[test]
fn a_window_whose_frame_mode_is_not_known_yet_gets_no_title_bar() -> TestResult {
    let windows = FramedWindows::listed(vec![client(TERMINAL, "bash")?], Vec::new());
    assert_eq!(windows.addresses(), BTreeSet::new());
    assert_eq!(windows.mode(TERMINAL.parse()?), None);
    Ok(())
}

#[test]
fn a_new_frame_mode_adds_or_removes_the_title_bar() -> TestResult {
    let mut windows = FramedWindows::listed(vec![client(TERMINAL, "bash")?], Vec::new());
    let terminal = TERMINAL.parse()?;
    windows.reframe(terminal, FrameMode::Lens);
    assert_eq!(windows.addresses(), BTreeSet::from([terminal]));
    windows.reframe(terminal, FrameMode::None);
    assert_eq!(windows.addresses(), BTreeSet::new());
    Ok(())
}

#[test]
fn a_frame_mode_of_a_window_that_is_not_listed_frames_nothing() -> TestResult {
    let mut windows = FramedWindows::listed(Vec::new(), Vec::new());
    let unknown = TERMINAL.parse()?;
    windows.reframe(unknown, FrameMode::Lens);
    assert_eq!(windows.addresses(), BTreeSet::new());
    assert_eq!(windows.mode(unknown), None);
    Ok(())
}

#[test]
fn a_new_title_replaces_the_old_one_of_a_framed_window() -> TestResult {
    let mut windows = FramedWindows::listed(
        vec![client(TERMINAL, "bash")?],
        vec![framed(TERMINAL, FrameMode::Lens)?],
    );
    let terminal = TERMINAL.parse()?;
    windows.retitle(terminal, "vim TODO.md".to_owned());
    assert_eq!(windows.title(terminal), Some("vim TODO.md"));
    Ok(())
}

#[test]
fn a_title_of_a_window_that_is_not_listed_frames_nothing() -> TestResult {
    let mut windows = FramedWindows::listed(Vec::new(), Vec::new());
    let unknown = TERMINAL.parse()?;
    windows.retitle(unknown, "vim TODO.md".to_owned());
    assert_eq!(windows.addresses(), BTreeSet::new());
    assert_eq!(windows.title(unknown), None);
    Ok(())
}

#[test]
fn a_bar_keeps_the_direction_it_opens_in_when_the_windows_are_listed_again() -> TestResult {
    let mut earlier = FramedWindows::listed(
        vec![client(TERMINAL, "bash")?, client(BROWSER, "Zen Browser")?],
        vec![framed(TERMINAL, FrameMode::Lens)?],
    );
    let terminal = TERMINAL.parse()?;
    let browser = BROWSER.parse()?;
    earlier.turn_bar(terminal, BarOpening::Downward);
    let relisted = FramedWindows::listed(
        vec![client(TERMINAL, "bash")?, client(BROWSER, "Zen Browser")?],
        vec![framed(TERMINAL, FrameMode::Lens)?],
    )
    .with_openings_of(&earlier);
    assert_eq!(relisted.opening(terminal), Some(BarOpening::Downward));
    assert_eq!(relisted.opening(browser), None);
    Ok(())
}

#[test]
fn a_bar_direction_of_a_window_that_is_not_listed_opens_nothing() -> TestResult {
    let mut windows = FramedWindows::listed(Vec::new(), Vec::new());
    let unknown = TERMINAL.parse()?;
    windows.turn_bar(unknown, BarOpening::Downward);
    assert_eq!(windows.opening(unknown), None);
    Ok(())
}
