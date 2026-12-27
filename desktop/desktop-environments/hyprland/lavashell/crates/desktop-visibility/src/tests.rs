// SPDX-License-Identifier: GPL-3.0-only
use super::{DesktopVisibility, VisibilityFile, VisibilityUnsaved};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
enum VisibilityTestFailure {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Unsaved(#[from] VisibilityUnsaved),
}

type TestResult = Result<(), VisibilityTestFailure>;

const WITHOUT_WIDGETS: DesktopVisibility = DesktopVisibility {
    icons: true,
    widgets: false,
};

struct Directory(PathBuf);

impl Directory {
    fn new(name: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn file(&self) -> VisibilityFile {
        VisibilityFile(self.0.join("visibility.json"))
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        if let Err(failure) = fs::remove_dir_all(&self.0) {
            log::warn!("{} is left behind: {failure}", self.0.display());
        }
    }
}

#[test]
fn everything_is_shown_until_something_is_hidden() -> TestResult {
    let file = Directory::new("visibility-default")?.file();
    assert_eq!(
        file.read(),
        DesktopVisibility {
            icons: true,
            widgets: true
        }
    );
    Ok(())
}

#[test]
fn a_saved_choice_is_read_again_and_replaces_the_earlier_one() -> TestResult {
    let directory = Directory::new("visibility-saved")?;
    let nothing = DesktopVisibility {
        icons: false,
        widgets: false,
    };
    for chosen in [nothing, WITHOUT_WIDGETS] {
        directory.file().save(chosen)?;
        assert_eq!(directory.file().read(), chosen);
    }
    Ok(())
}

#[test]
fn a_field_that_is_missing_from_the_file_counts_as_shown() -> TestResult {
    let directory = Directory::new("visibility-partial")?;
    fs::write(&directory.file().0, r#"{"widgets":false}"#)?;
    assert_eq!(directory.file().read(), WITHOUT_WIDGETS);
    Ok(())
}

#[test]
fn a_broken_file_shows_everything() -> TestResult {
    let directory = Directory::new("visibility-broken")?;
    fs::write(&directory.file().0, "{")?;
    assert_eq!(directory.file().read(), DesktopVisibility::default());
    Ok(())
}

#[test]
fn a_choice_that_cannot_be_saved_says_so() {
    let nowhere = VisibilityFile("/nonexistent/visibility.json".into());
    assert!(nowhere.save(WITHOUT_WIDGETS).is_err());
}
