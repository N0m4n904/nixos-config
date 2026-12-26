// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::sync::mpsc::{self, RecvError};
use std::thread;
use std::{env, process};

#[derive(Debug, thiserror::Error)]
enum ShortcutTestFailure {
    #[error(transparent)]
    Files(#[from] io::Error),
    #[error(transparent)]
    WatchEnded(#[from] RecvError),
}

struct Home(PathBuf);

impl Home {
    fn new(test: &str) -> io::Result<Self> {
        let home = env::temp_dir().join(format!("shortcuts-{}-{test}", process::id()));
        fs::create_dir(&home)?;
        Ok(Self(home))
    }

    fn desktop(&self) -> PathBuf {
        self.0.join(DEFAULT_FOLDER)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        if let Err(failure) = fs::remove_dir_all(&self.0) {
            log::warn!("{} stays behind: {failure}", self.0.display());
        }
    }
}

fn names(shortcuts: &[Shortcut]) -> Vec<String> {
    (shortcuts.iter())
        .map(|shortcut| shortcut.name.clone())
        .collect()
}

#[test]
fn programs_are_listed_by_name_and_everything_else_is_left_out() -> Result<(), ShortcutTestFailure>
{
    let home = Home::new("listed")?;
    let desktop = home.desktop();
    fs::create_dir_all(desktop.join("folder.desktop"))?;
    let write = |file: &str, content: &str| fs::write(desktop.join(file), content);
    let entry = |keys: &str| format!("[Desktop Entry]\n{keys}\n");
    write(
        "Space Game 2.desktop",
        &entry("Type=Application\nName=space Game 2\nIcon=steam_icon_1"),
    )?;
    write("a.desktop", &entry("Type=Application\nName=Zebra"))?;
    write("b.desktop", &entry("Type=Application\nName=Ant"))?;
    write(
        "hidden.desktop",
        &entry("Type=Application\nName=Hidden\nHidden=true"),
    )?;
    write(
        "link.desktop",
        &entry("Type=Link\nName=Link\nURL=https://example.org"),
    )?;
    write("broken.desktop", "no entry")?;
    write("notes.txt", &entry("Type=Application\nName=Notes"))?;
    let shortcuts = shortcuts_in(&desktop);
    assert_eq!(names(&shortcuts), ["Ant", "space Game 2", "Zebra"]);
    assert_eq!(
        shortcuts.get(1),
        Some(&Shortcut {
            file: desktop.join("Space Game 2.desktop"),
            name: "space Game 2".to_owned(),
            icon: Some(AppIcon::new("steam_icon_1")),
        })
    );
    Ok(())
}

#[test]
fn changes_are_reported_also_after_the_folder_was_made_anew() -> Result<(), ShortcutTestFailure> {
    let home = Home::new("followed")?;
    let desktop = home.desktop();
    let (reports, reported) = mpsc::channel();
    let followed = desktop.clone();
    let following = thread::spawn(move || {
        follow(&followed, |found| {
            if let Err(refusal) = reports.send(names(found)) {
                log::debug!("the test ended: {refusal}");
            }
        })
    });
    let entry = "[Desktop Entry]\nType=Application\nName=Game\n";
    assert_eq!(reported.recv()?, Vec::<String>::new());
    for _ in 0..2 {
        fs::create_dir(&desktop)?;
        fs::write(desktop.join("game.desktop"), entry)?;
        assert_eq!(reported.recv()?, ["Game"]);
        fs::remove_dir_all(&desktop)?;
        assert_eq!(reported.recv()?, Vec::<String>::new());
    }
    assert!(!following.is_finished());
    Ok(())
}
