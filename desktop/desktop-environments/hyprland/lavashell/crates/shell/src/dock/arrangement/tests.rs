// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_ipc::{LayoutPosition, MonitorId, WindowAddressRefusal, WindowSize};
use hyprland_shell_data::apps::{DesktopId, DesktopIdRefusal};

#[derive(Debug, thiserror::Error)]
enum DockTestFailure {
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
    #[error(transparent)]
    Id(#[from] DesktopIdRefusal),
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
    arranged_with(clients, &[])
}

fn arranged_with(
    clients: &[Client],
    placements: &[WindowPlacement],
) -> Result<Arrangement, DockTestFailure> {
    let desktop = Desktop {
        clients,
        placements,
        shown_workspace: Some(&SHOWN),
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
            Some(WindowCommand::Launch(DesktopId::from_file_name(
                "signal.desktop"
            )?)),
            Some(WindowCommand::BringToFront("0x5d9cc9cf1200".parse()?)),
            Some(WindowCommand::BringToFront("0x5d9cc9e1b3c0".parse()?)),
            Some(WindowCommand::BringToFront("0x5d9cc9f0e300".parse()?)),
        ]
    );
    Ok(())
}

#[test]
fn only_a_fullscreen_window_on_the_shown_workspace_moves_the_dock_aside() -> TestResult {
    let mut clients = session()?;
    assert!(!arranged(&clients)?.window_beneath_shown);
    clients[0].fullscreen = Fullscreen::On;
    assert!(!arranged(&clients)?.window_beneath_shown);
    clients[1].fullscreen = Fullscreen::On;
    assert!(arranged(&clients)?.window_beneath_shown);
    Ok(())
}

#[test]
fn only_a_maximized_or_snapped_window_on_the_shown_workspace_moves_the_dock_aside() -> TestResult {
    let clients = session()?;
    let placed = |index: usize, placement| WindowPlacement {
        address: clients[index].address,
        placement,
    };
    let free_shown = [placed(1, Placement::Free)];
    assert!(!arranged_with(&clients, &free_shown)?.window_beneath_shown);
    let snapped_shown = [placed(1, Placement::SnappedLeft)];
    assert!(arranged_with(&clients, &snapped_shown)?.window_beneath_shown);
    let maximized_elsewhere = [placed(0, Placement::Maximized)];
    assert!(!arranged_with(&clients, &maximized_elsewhere)?.window_beneath_shown);
    let maximized_shown = [placed(2, Placement::Maximized)];
    assert!(arranged_with(&clients, &maximized_shown)?.window_beneath_shown);
    Ok(())
}
