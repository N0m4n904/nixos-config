// SPDX-License-Identifier: GPL-3.0-only
use crate::quantity::Usage;
use procfs::MountEntry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SYSTEM: &str = "System";
const READ_ONLY: &str = "ro";
const BOOT: &str = "/boot";
// How the kernel writes the characters that would break a line of the mount table apart
// (https://github.com/torvalds/linux/blob/v6.18/fs/proc_namespace.c, checked 2026-12-26). The
// backslash comes last, so that it starts no other escape.
const ESCAPES: [(&str, &str); 5] = [
    ("\\040", " "),
    ("\\011", "\t"),
    ("\\012", "\n"),
    ("\\043", "#"),
    ("\\134", "\\"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    pub name: String,
    pub usage: Usage,
}

#[must_use]
pub fn fullest() -> Option<Disk> {
    let mounts = procfs::mounts()
        .inspect_err(|failure| log::warn!("the mounted disks cannot be listed: {failure}"))
        .ok()?;
    (disk_roots(&mounts).iter())
        .filter_map(|root| {
            Some(Disk {
                name: name_of(root),
                usage: usage_of(root)?,
            })
        })
        .max_by_key(|disk| disk.usage.share())
}

/// One place for every mounted disk that files can be written to: the one nearest to `/`.
fn disk_roots(mounts: &[MountEntry]) -> Vec<PathBuf> {
    let mut roots: BTreeMap<&str, PathBuf> = BTreeMap::new();
    let written_disks = (mounts.iter())
        .filter(|mount| mount.fs_spec.starts_with("/dev/"))
        .filter(|mount| !mount.fs_mntops.contains_key(READ_ONLY));
    for mount in written_disks {
        let place = mount_point(mount);
        let root = roots.entry(&mount.fs_spec).or_insert_with(|| place.clone());
        if place.components().count() < root.components().count() {
            *root = place;
        }
    }
    (roots.into_values())
        .filter(|root| !root.starts_with(BOOT))
        .collect()
}

fn mount_point(mount: &MountEntry) -> PathBuf {
    (ESCAPES.iter())
        .fold(mount.fs_file.clone(), |path, (escape, character)| {
            path.replace(escape, character)
        })
        .into()
}

fn name_of(root: &Path) -> String {
    root.file_name().map_or_else(
        || SYSTEM.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

// Like df, this leaves the blocks reserved for the administrator out of the total.
fn usage_of(root: &Path) -> Option<Usage> {
    let state = rustix::fs::statvfs(root)
        .inspect_err(|failure| log::debug!("{} cannot be measured: {failure}", root.display()))
        .ok()?;
    let used = (state.f_blocks.checked_sub(state.f_bfree)?).checked_mul(state.f_frsize)?;
    let free = state.f_bavail.checked_mul(state.f_frsize)?;
    Usage::of_bytes(used, used.checked_add(free)?)
}

#[cfg(test)]
mod tests;
