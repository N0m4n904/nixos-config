// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::WindowAddressRefusal;
use hyprland_shell_data::apps::{App, AppLaunch, DesktopId, DesktopIdRefusal};
use lavashell::prelude::{Dp, Size};

#[derive(Debug, thiserror::Error)]
enum FoundTestFailure {
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
    #[error(transparent)]
    Id(#[from] DesktopIdRefusal),
}

type TestResult = Result<(), FoundTestFailure>;

fn app(file_name: &str, name: &str) -> Result<ShownApp, DesktopIdRefusal> {
    Ok(ShownApp {
        app: App {
            id: DesktopId::from_file_name(file_name)?,
            file: file_name.into(),
            name: name.to_owned(),
            description: None,
            keywords: Vec::new(),
            icon: None,
        },
        icon: None,
    })
}

fn window(address: &str, title: &str, app_name: &str) -> Result<ShownWindow, WindowAddressRefusal> {
    Ok(ShownWindow {
        monitor: Some("AW3423DW".to_owned()),
        output: None,
        hidden_workspace: None,
        reaches_onto_monitor: true,
        size: Size::new(Dp::new(1700.0), Dp::new(1390.0)),
        address: address.parse()?,
        title: title.to_owned(),
        app_name: app_name.to_owned(),
        icon: None,
        picture: None,
    })
}

const MAIN_OUTPUT: &str = "DP-2";

fn on_output(output: &str, window: ShownWindow) -> ShownWindow {
    ShownWindow {
        output: Some(output.to_owned()),
        ..window
    }
}

fn installed() -> Result<Vec<ShownApp>, DesktopIdRefusal> {
    Ok(vec![
        app("org.gnome.Terminal.desktop", "Terminal")?,
        app("org.telegram.desktop.desktop", "Telegram")?,
        app("zen-beta.desktop", "Zen Browser (Beta)")?,
    ])
}

fn open() -> Result<Vec<ShownWindow>, WindowAddressRefusal> {
    Ok(vec![
        on_output(
            MAIN_OUTPUT,
            window(
                "0x5d9cc9e04a80",
                "Hyprland Wiki — Zen Browser",
                "Zen Browser (Beta)",
            )?,
        ),
        on_output(
            MAIN_OUTPUT,
            window(
                "0x5d9cc9cf1200",
                "noah@triceratops: ~/Documents",
                "Terminal",
            )?,
        ),
        window("0x5d9cc9e1b3c0", "Release notes", "Text Editor")?,
        on_output("HDMI-A-1", window("0x5d9cc9e2c4d0", "Signal", "Signal")?),
    ])
}

fn titles(found: &Found<'_>) -> Vec<String> {
    found
        .windows
        .iter()
        .map(|window| window.title.clone())
        .collect()
}

fn names(found: &Found<'_>) -> Vec<String> {
    found
        .apps
        .iter()
        .map(|shown| shown.app.name.clone())
        .collect()
}

#[test]
fn without_search_text_every_app_and_every_window_on_the_output_are_found() -> TestResult {
    let (apps, windows) = (installed()?, open()?);
    let found = Found::of(&apps, &windows, None, Some(MAIN_OUTPUT));
    assert_eq!(
        names(&found),
        ["Terminal", "Telegram", "Zen Browser (Beta)"]
    );
    assert_eq!(
        titles(&found),
        [
            "Hyprland Wiki — Zen Browser",
            "noah@triceratops: ~/Documents"
        ]
    );
    Ok(())
}

#[test]
fn a_search_finds_windows_by_title_and_by_app_name() -> TestResult {
    let (apps, windows) = (installed()?, open()?);
    let text = SearchText::new("te");
    let found = Found::of(&apps, &windows, text.as_ref(), Some(MAIN_OUTPUT));
    assert_eq!(names(&found), ["Telegram", "Terminal"]);
    let text = SearchText::new("wiki");
    let found_by_title = Found::of(&apps, &windows, text.as_ref(), Some(MAIN_OUTPUT));
    assert_eq!(titles(&found_by_title), ["Hyprland Wiki — Zen Browser"]);
    assert_eq!(
        titles(&found),
        ["noah@triceratops: ~/Documents", "Release notes"]
    );
    Ok(())
}

#[test]
fn a_search_without_matches_finds_nothing() -> TestResult {
    let (apps, windows) = (installed()?, open()?);
    let text = SearchText::new("photoshop");
    assert!(Found::of(&apps, &windows, text.as_ref(), Some(MAIN_OUTPUT)).is_empty());
    Ok(())
}

#[test]
fn a_selected_app_launches_and_a_selected_window_gets_focus() -> TestResult {
    let (apps, windows) = (installed()?, open()?);
    let found = Found::of(&apps, &windows, None, Some(MAIN_OUTPUT));
    let command = |section, index| found.command(Selection { section, index });
    assert_eq!(
        command(Section::Apps, 1),
        Some(WindowCommand::Launch(AppLaunch::ById(
            DesktopId::from_file_name("org.telegram.desktop.desktop")?
        )))
    );
    assert_eq!(
        command(Section::Windows, 1),
        Some(WindowCommand::BringToFront("0x5d9cc9cf1200".parse()?))
    );
    assert_eq!(command(Section::Windows, 2), None);
    Ok(())
}

#[test]
fn a_window_on_a_hidden_workspace_is_found_and_names_the_workspace() -> TestResult {
    let hidden = ShownWindow {
        hidden_workspace: Some("2".to_owned()),
        ..on_output(
            MAIN_OUTPUT,
            window("0x5d9cc9e3d5e0", "Terminal", "Terminal")?,
        )
    };
    let windows = [hidden];
    let found = Found::of(&[], &windows, None, Some(MAIN_OUTPUT));
    assert_eq!(found.windows[0].label(), "Terminal, workspace 2");
    Ok(())
}
