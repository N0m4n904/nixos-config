// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use freedesktop_desktop_entry::DecodeError;

#[derive(Debug, thiserror::Error)]
enum AppTestFailure {
    #[error(transparent)]
    Entry(#[from] DecodeError),
    #[error(transparent)]
    Id(#[from] DesktopIdRefusal),
}

fn entry(path: &str, keys: &str) -> Result<DesktopEntry, DecodeError> {
    let file = format!("[Desktop Entry]\nType=Application\n{keys}\n");
    DesktopEntry::from_str(path, &file, None::<&[&str]>)
}

fn catalog() -> Result<AppCatalog, DecodeError> {
    Ok(AppCatalog::from_entries(vec![
        entry(
            "/home/noah/.local/share/applications/spotify.desktop",
            "Name=Spotify (patched)\nIcon=spotify-client\nStartupWMClass=spotify",
        )?,
        entry(
            "/run/current-system/sw/share/applications/spotify.desktop",
            "Name=Spotify\nIcon=spotify-client\nStartupWMClass=spotify",
        )?,
        entry(
            "/run/current-system/sw/share/applications/zen-beta.desktop",
            "Name=Zen Browser (Beta)\nIcon=zen-browser",
        )?,
        entry(
            "/run/current-system/sw/share/applications/org.gnome.Terminal.desktop",
            "Name=Terminal\nComment=Use the command line\nKeywords=shell;prompt;\nIcon=/run/current-system/sw/share/icons/terminal.svg",
        )?,
        entry(
            "/run/current-system/sw/share/applications/htop.desktop",
            "Name=Htop\nNoDisplay=true",
        )?,
        entry(
            "/run/current-system/sw/share/applications/removed.desktop",
            "Name=Removed\nHidden=true",
        )?,
        entry(
            "/run/current-system/sw/share/applications/nameless.desktop",
            "Icon=nameless",
        )?,
    ]))
}

#[test]
fn a_pinned_id_names_the_entry_first_in_the_data_directory_order() -> Result<(), AppTestFailure> {
    let spotify = DesktopId::from_file_name("spotify.desktop")?;
    assert_eq!(
        catalog()?.app(&spotify),
        Some(App {
            id: spotify,
            file: "/home/noah/.local/share/applications/spotify.desktop".into(),
            name: "Spotify (patched)".to_owned(),
            description: None,
            keywords: Vec::new(),
            icon: Some(AppIcon::new("spotify-client")),
        })
    );
    Ok(())
}

#[test]
fn a_window_class_finds_its_app_by_startup_class_then_by_id() -> Result<(), AppTestFailure> {
    let catalog = catalog()?;
    let found: Vec<Option<String>> = ["spotify", "zen-beta", "org.gnome.Terminal", "foot"]
        .iter()
        .map(|class| catalog.app_of_window(class).map(|app| app.id.file_name()))
        .collect();
    assert_eq!(
        found,
        [
            Some("spotify.desktop".to_owned()),
            Some("zen-beta.desktop".to_owned()),
            Some("org.gnome.Terminal.desktop".to_owned()),
            None,
        ]
    );
    Ok(())
}

#[test]
fn the_shown_apps_skip_hidden_entries_and_follow_the_name() -> Result<(), AppTestFailure> {
    let names: Vec<String> = (catalog()?.shown_apps().into_iter())
        .map(|app| app.name)
        .collect();
    assert_eq!(
        names,
        ["Spotify (patched)", "Terminal", "Zen Browser (Beta)"]
    );
    Ok(())
}

#[test]
fn a_shown_app_carries_its_comment_and_keywords() -> Result<(), AppTestFailure> {
    let terminal = DesktopId::from_file_name("org.gnome.Terminal.desktop")?;
    let app = catalog()?.app(&terminal);
    assert_eq!(
        app.map(|app| (app.description, app.keywords)),
        Some((
            Some("Use the command line".to_owned()),
            vec!["shell".to_owned(), "prompt".to_owned()]
        ))
    );
    Ok(())
}

#[test]
fn an_entry_without_a_name_is_no_app() -> Result<(), AppTestFailure> {
    let nameless = DesktopId::from_file_name("nameless.desktop")?;
    assert_eq!(catalog()?.app(&nameless), None);
    Ok(())
}

#[test]
fn a_favourite_must_be_a_desktop_file_name() {
    assert!(matches!(
        DesktopId::from_file_name("spotify"),
        Err(DesktopIdRefusal::NoExtension(_))
    ));
}

#[test]
fn an_app_is_started_by_its_file_unless_its_id_follows_the_specification()
-> Result<(), AppTestFailure> {
    for (file, launch) in [
        (
            "/run/current-system/sw/share/applications/org.gnome.Terminal.desktop",
            AppLaunch::ById(DesktopId::from_file_name("org.gnome.Terminal.desktop")?),
        ),
        (
            "/run/current-system/sw/share/applications/NoRisk Launcher.desktop",
            AppLaunch::ByFile(
                "/run/current-system/sw/share/applications/NoRisk Launcher.desktop".into(),
            ),
        ),
        (
            "/home/noah/.local/share/applications/Assassin's Creed Shadows.desktop",
            AppLaunch::ByFile(
                "/home/noah/.local/share/applications/Assassin's Creed Shadows.desktop".into(),
            ),
        ),
        (
            "/home/noah/.local/share/applications/wine/Programs/(Default)/Übung;1.desktop",
            AppLaunch::ByFile(
                "/home/noah/.local/share/applications/wine/Programs/(Default)/Übung;1.desktop"
                    .into(),
            ),
        ),
        (
            "/home/noah/.local/share/applications/-game.desktop",
            AppLaunch::ByFile("/home/noah/.local/share/applications/-game.desktop".into()),
        ),
    ] {
        let catalog = AppCatalog::from_entries(vec![entry(file, "Name=Game")?]);
        let launches: Vec<AppLaunch> = catalog.shown_apps().iter().map(App::launch).collect();
        assert_eq!(launches, [launch]);
    }
    Ok(())
}

#[test]
fn an_absolute_icon_names_its_file_by_kind() {
    assert_eq!(
        IconFile::of("/run/current-system/sw/share/icons/terminal.svg".into()),
        Some(IconFile::Svg(
            "/run/current-system/sw/share/icons/terminal.svg".into()
        ))
    );
    assert_eq!(IconFile::of("/usr/share/pixmaps/old.xpm".into()), None);
}
