// SPDX-License-Identifier: GPL-3.0-only
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};
use rustix::io::Errno;
use std::ffi::OsString;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

// https://man7.org/linux/man-pages/man7/inotify.7.html (checked 2026-12-26): an event is 16 bytes
// followed by a file name of at most 256, so this always holds several.
const BUFFER_BYTES: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum FolderWatchFailed {
    #[error("{} is no folder with a name inside another one", .0.display())]
    Nameless(PathBuf),
    #[error("the kernel offers no file notifications")]
    Unavailable(#[source] Errno),
    #[error("{} cannot be watched", folder.display())]
    Refused {
        folder: PathBuf,
        #[source]
        cause: Errno,
    },
    #[error("the file notifications cannot be read")]
    Unreadable(#[source] Errno),
}

/// Notices changes in a folder, also while it does not exist yet or is made anew.
pub struct FolderWatch {
    notifications: OwnedFd,
    folder: PathBuf,
    name: OsString,
    parent: i32,
    itself: Option<i32>,
}

impl FolderWatch {
    pub fn start(folder: &Path) -> Result<Self, FolderWatchFailed> {
        let (Some(parent), Some(name)) = (folder.parent(), folder.file_name()) else {
            return Err(FolderWatchFailed::Nameless(folder.to_owned()));
        };
        let notifications =
            inotify::init(CreateFlags::CLOEXEC).map_err(FolderWatchFailed::Unavailable)?;
        let places = WatchFlags::CREATE
            | WatchFlags::DELETE
            | WatchFlags::MOVED_FROM
            | WatchFlags::MOVED_TO
            | WatchFlags::ONLYDIR;
        let parent = inotify::add_watch(&notifications, parent, places)
            .map_err(|cause| refused(parent, cause))?;
        Ok(Self {
            notifications,
            folder: folder.to_owned(),
            name: name.to_owned(),
            parent,
            itself: None,
        })
    }

    /// Watches the folder that has the name now. Watching the same folder again changes nothing.
    pub fn follow_folder(&mut self) -> Result<(), FolderWatchFailed> {
        let contents = WatchFlags::CREATE
            | WatchFlags::DELETE
            | WatchFlags::MOVED_FROM
            | WatchFlags::MOVED_TO
            | WatchFlags::CLOSE_WRITE
            | WatchFlags::ONLYDIR;
        self.itself = match inotify::add_watch(&self.notifications, &self.folder, contents) {
            Ok(watch) => Some(watch),
            Err(Errno::NOENT) => None,
            Err(cause) => return Err(refused(&self.folder, cause)),
        };
        Ok(())
    }

    pub fn wait_for_change(&self) -> Result<(), FolderWatchFailed> {
        let mut buffer = [MaybeUninit::uninit(); BUFFER_BYTES];
        let mut events = Reader::new(&self.notifications, &mut buffer);
        loop {
            let event = events.next().map_err(FolderWatchFailed::Unreadable)?;
            let names_folder =
                || (event.file_name()).is_some_and(|name| name.to_bytes() == self.name.as_bytes());
            let changed = Some(event.wd()) == self.itself
                || (event.wd() == self.parent && names_folder())
                || event.events().contains(ReadFlags::QUEUE_OVERFLOW);
            if changed {
                return Ok(());
            }
        }
    }
}

fn refused(folder: &Path, cause: Errno) -> FolderWatchFailed {
    FolderWatchFailed::Refused {
        folder: folder.to_owned(),
        cause,
    }
}
