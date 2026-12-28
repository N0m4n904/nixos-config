// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::{
    Client, Fullscreen, LayoutPosition, MonitorId, NormalWorkspace, WindowAddressRefusal,
    WindowSize, Workspace,
};
use hyprland_shell_data::apps::{AppLaunch, DesktopId, DesktopIdRefusal};

#[derive(Debug, thiserror::Error)]
enum DockTestFailure {
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
    #[error(transparent)]
    Id(#[from] DesktopIdRefusal),
}

type TestResult = Result<(), DockTestFailure>;

fn app(file_name: &str, name: &str) -> Result<App, DesktopIdRefusal> {
    Ok(App {
        id: DesktopId::from_file_name(file_name)?,
        file: file_name.into(),
        name: name.to_owned(),
        description: None,
        keywords: Vec::new(),
        icon: None,
    })
}

fn installed(class: &str) -> Option<App> {
    let found = match class {
        "spotify" => app("spotify.desktop", "Spotify"),
        "zen-beta" => app("zen-beta.desktop", "Zen Browser (Beta)"),
        "org.gnome.Terminal" => app("org.gnome.Terminal.desktop", "Terminal"),
        "thunderbird" => app("thunderbird.desktop", "Thunderbird"),
        _ => return None,
    };
    found.ok()
}

fn pinned() -> Result<Vec<App>, DesktopIdRefusal> {
    Ok(vec![
        app("signal.desktop", "Signal")?,
        app("org.gnome.Terminal.desktop", "Terminal")?,
        app("zen-beta.desktop", "Zen Browser (Beta)")?,
        app("spotify.desktop", "Spotify")?,
    ])
}

fn window(
    address: &str,
    class: &str,
    workspace: Workspace,
) -> Result<Client, WindowAddressRefusal> {
    Ok(Client {
        address: address.parse()?,
        class: class.to_owned(),
        title: class.to_owned(),
        workspace,
        monitor: MonitorId(0),
        at: LayoutPosition { x: 0, y: 0 },
        size: WindowSize {
            width: 1280,
            height: 720,
        },
        fullscreen: Fullscreen::Off,
        focus_history: 1,
    })
}

fn on_workspace(id: i64) -> Workspace {
    Workspace::Normal(NormalWorkspace {
        id,
        name: id.to_string(),
    })
}

fn session() -> Result<Vec<Client>, WindowAddressRefusal> {
    let mut zen = window("0x5d9cc9e04a80", "zen-beta", on_workspace(2))?;
    zen.focus_history = 0;
    Ok(vec![
        window("0x5d9cc9cf1200", "org.gnome.Terminal", on_workspace(1))?,
        zen,
        window("0x5d9cc9e1b3c0", "zen-beta", on_workspace(2))?,
        window("0x5d9cc9f0e300", "spotify", on_workspace(3))?,
        window("0x5d9cc9f2a100", "thunderbird", on_workspace(2))?,
        window("0x5d9cc9f4b200", "hyprland-frame", on_workspace(2))?,
    ])
}

fn arranged(clients: &[Client]) -> Result<Arrangement, DockTestFailure> {
    let windows = MainMonitorWindows {
        clients: clients.to_vec(),
        placements: Vec::new(),
        shown_workspace: None,
        clock_covered: false,
        widgets_hidden: false,
    };
    Ok(Arrangement::of(&pinned()?, &windows, installed))
}

fn tile<'a>(arrangement: &'a Arrangement, name: &str) -> Option<&'a DockTile> {
    (arrangement.tiles.iter()).find(|tile| tile.app.name == name)
}

#[test]
fn pinned_apps_come_first_in_their_order_then_running_ones() -> TestResult {
    let arrangement = arranged(&session()?)?;
    let names: Vec<&str> = (arrangement.tiles.iter())
        .map(|tile| tile.app.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Signal",
            "Terminal",
            "Zen Browser (Beta)",
            "Spotify",
            "Thunderbird"
        ]
    );
    Ok(())
}

#[test]
fn the_mark_shows_whether_an_app_has_none_one_or_several_windows() -> TestResult {
    let arrangement = arranged(&session()?)?;
    let marks: Vec<RunningMark> = (arrangement.tiles.iter())
        .map(DockTile::running_mark)
        .collect();
    assert_eq!(
        marks,
        [
            RunningMark::None,
            RunningMark::Dot,
            RunningMark::WideDot,
            RunningMark::Dot,
            RunningMark::Dot,
        ]
    );
    Ok(())
}

#[test]
fn a_press_starts_focuses_or_cycles() -> TestResult {
    let arrangement = arranged(&session()?)?;
    let commands: Vec<Option<WindowCommand>> =
        ["Signal", "Terminal", "Zen Browser (Beta)", "Spotify"]
            .iter()
            .map(|name| tile(&arrangement, name).map(DockTile::command_on_press))
            .collect();
    assert_eq!(
        commands,
        [
            Some(WindowCommand::Launch(AppLaunch::ById(
                DesktopId::from_file_name("signal.desktop")?
            ))),
            Some(WindowCommand::BringToFront("0x5d9cc9cf1200".parse()?)),
            Some(WindowCommand::BringToFront("0x5d9cc9e1b3c0".parse()?)),
            Some(WindowCommand::BringToFront("0x5d9cc9f0e300".parse()?)),
        ]
    );
    Ok(())
}
