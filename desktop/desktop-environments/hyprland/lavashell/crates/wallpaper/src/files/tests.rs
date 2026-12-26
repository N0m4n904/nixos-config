// SPDX-License-Identifier: GPL-3.0-only
use super::{ChoiceRefused, WallpaperFiles};
use crate::WallpaperUnreadable;
use image::{ImageError, ImageFormat, Rgb, RgbImage};
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const DEFAULT_WIDTH: u32 = 64;
const CHOSEN_WIDTH: u32 = 80;

#[derive(Debug, thiserror::Error)]
enum FilesTestFailure {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Image(#[from] ImageError),
    #[error(transparent)]
    Refused(#[from] ChoiceRefused),
    #[error(transparent)]
    Unreadable(#[from] WallpaperUnreadable),
}

type TestResult = Result<(), FilesTestFailure>;

struct Directory(PathBuf);

impl Directory {
    fn new(name: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn picture(&self, name: &str, width: u32) -> Result<PathBuf, ImageError> {
        let file = self.0.join(name);
        RgbImage::from_pixel(width, 36, Rgb([40, 90, 160]))
            .save_with_format(&file, ImageFormat::Png)?;
        Ok(file)
    }

    fn files(&self) -> Result<WallpaperFiles, ImageError> {
        Ok(WallpaperFiles {
            default: self.picture("default.png", DEFAULT_WIDTH)?,
            chosen: self.0.join("chosen"),
        })
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        if let Err(failure) = fs::remove_dir_all(&self.0) {
            log::warn!("{} is left behind: {failure}", self.0.display());
        }
    }
}

fn shown_width(files: &WallpaperFiles) -> Result<u32, WallpaperUnreadable> {
    files.read().map(|wallpaper| wallpaper.0.width())
}

#[test]
fn the_default_is_shown_until_a_picture_is_chosen() -> TestResult {
    let directory = Directory::new("wallpaper-default")?;
    let files = directory.files()?;
    assert_eq!(shown_width(&files)?, DEFAULT_WIDTH);
    files.choose(&directory.picture("lake.png", CHOSEN_WIDTH)?)?;
    assert_eq!(shown_width(&files)?, CHOSEN_WIDTH);
    Ok(())
}

#[test]
fn a_chosen_picture_stays_when_its_original_is_deleted() -> TestResult {
    let directory = Directory::new("wallpaper-original")?;
    let files = directory.files()?;
    let original = directory.picture("lake.png", CHOSEN_WIDTH)?;
    files.choose(&original)?;
    fs::remove_file(original)?;
    assert_eq!(shown_width(&files)?, CHOSEN_WIDTH);
    Ok(())
}

#[test]
fn a_chosen_private_picture_becomes_readable_for_the_login_screen() -> TestResult {
    let directory = Directory::new("wallpaper-private")?;
    let files = directory.files()?;
    let original = directory.picture("lake.png", CHOSEN_WIDTH)?;
    fs::set_permissions(&original, Permissions::from_mode(0o600))?;
    files.choose(&original)?;
    let mode = fs::metadata(&files.chosen)?.permissions().mode();
    assert_eq!(mode & 0o777, 0o644);
    Ok(())
}

#[test]
fn a_file_that_is_no_picture_is_refused_and_the_earlier_choice_stays() -> TestResult {
    let directory = Directory::new("wallpaper-refused")?;
    let files = directory.files()?;
    files.choose(&directory.picture("lake.png", CHOSEN_WIDTH)?)?;
    let broken = directory.0.join("broken.jpg");
    fs::write(&broken, "no picture")?;
    let refused = files.choose(&broken);
    assert!(matches!(refused, Err(ChoiceRefused::Unreadable(_))));
    assert_eq!(shown_width(&files)?, CHOSEN_WIDTH);
    Ok(())
}

#[test]
fn a_choice_that_cannot_be_saved_says_so() -> TestResult {
    let directory = Directory::new("wallpaper-unsaved")?;
    let files = WallpaperFiles {
        chosen: Path::new("/nonexistent/chosen").to_owned(),
        ..directory.files()?
    };
    let refused = files.choose(&files.default);
    assert!(matches!(refused, Err(ChoiceRefused::Unsaved { .. })));
    Ok(())
}
