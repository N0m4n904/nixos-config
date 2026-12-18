// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::{SpecialWorkspaceRefusal, WindowAddressRefusal};
use hyprland_shell_data::apps::{DesktopId, DesktopIdRefusal};

#[derive(Debug, thiserror::Error)]
enum DockTestFailure {
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
    #[error(transparent)]
    Id(#[from] DesktopIdRefusal),
    #[error(transparent)]
    Workspace(#[from] SpecialWorkspaceRefusal),
}

type TestResult = Result<(), DockTestFailure>;

const SHOWN: NormalWorkspace = NormalWorkspace {
    id: 2,
    name: String::new(),
};

fn app(file_name: &str, name: &str) -> Result<App, DesktopIdRefusal> {
    Ok(App {
        id: DesktopId::from_file_name(file_name)?,
        name: name.to_owned(),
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

fn minimized_workspace() -> Workspace {
    Workspace::Special {
        name: "special:minimized".to_owned(),
    }
}

fn session() -> Result<Vec<Client>, WindowAddressRefusal> {
    let mut zen = window("0x5d9cc9e04a80", "zen-beta", on_workspace(2))?;
    zen.focus_history = 0;
    Ok(vec![
        window("0x5d9cc9cf1200", "org.gnome.Terminal", on_workspace(1))?,
        zen,
        window("0x5d9cc9e1b3c0", "zen-beta", on_workspace(2))?,
        window("0x5d9cc9f0e300", "spotify", minimized_workspace())?,
        window("0x5d9cc9f2a100", "thunderbird", on_workspace(2))?,
        window("0x5d9cc9f4b200", "hyprland-frame", on_workspace(2))?,
    ])
}

fn arranged(clients: &[Client]) -> Result<Arrangement, DockTestFailure> {
    let minimized: SpecialWorkspace = "minimized".parse()?;
    let desktop = Desktop {
        clients,
        shown_workspace: Some(&SHOWN),
        minimized: &minimized,
    };
    Ok(Arrangement::of(&pinned()?, &desktop, installed))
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
fn the_mark_shows_whether_an_app_has_none_one_several_or_only_minimized_windows() -> TestResult {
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
            RunningMark::HollowDot,
            RunningMark::Dot,
        ]
    );
    Ok(())
}

#[test]
fn a_press_starts_focuses_cycles_or_brings_back() -> TestResult {
    let arrangement = arranged(&session()?)?;
    let commands: Vec<Option<WindowCommand>> =
        ["Signal", "Terminal", "Zen Browser (Beta)", "Spotify"]
            .iter()
            .map(|name| tile(&arrangement, name).map(DockTile::command_on_press))
            .collect();
    assert_eq!(
        commands,
        [
            Some(WindowCommand::Launch(DesktopId::from_file_name(
                "signal.desktop"
            )?)),
            Some(WindowCommand::Focus("0x5d9cc9cf1200".parse()?)),
            Some(WindowCommand::Focus("0x5d9cc9e1b3c0".parse()?)),
            Some(WindowCommand::BringBack("0x5d9cc9f0e300".parse()?)),
        ]
    );
    Ok(())
}

#[test]
fn cycling_reaches_a_minimized_window_and_brings_it_back() -> TestResult {
    let mut clients = session()?;
    clients[2].workspace = minimized_workspace();
    let arrangement = arranged(&clients)?;
    assert_eq!(
        tile(&arrangement, "Zen Browser (Beta)").map(DockTile::command_on_press),
        Some(WindowCommand::BringBack("0x5d9cc9e1b3c0".parse()?))
    );
    Ok(())
}

#[test]
fn only_a_fullscreen_window_on_the_shown_workspace_moves_the_dock_aside() -> TestResult {
    let mut clients = session()?;
    assert!(!arranged(&clients)?.fullscreen_shown);
    clients[0].fullscreen = Fullscreen::On;
    assert!(!arranged(&clients)?.fullscreen_shown);
    clients[1].fullscreen = Fullscreen::On;
    assert!(arranged(&clients)?.fullscreen_shown);
    Ok(())
}
