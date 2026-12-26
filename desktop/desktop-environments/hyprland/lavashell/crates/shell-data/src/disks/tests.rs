// SPDX-License-Identifier: GPL-3.0-only
use super::{disk_roots, name_of};
use procfs::{FromRead, MountEntry, ProcError};
use std::path::{Path, PathBuf};

const MOUNTS: &str = "\
/dev/mapper/main /home btrfs rw,noatime,subvol=/home 0 0
/dev/mapper/main / btrfs rw,noatime,subvol=/root 0 0
/dev/mapper/main /nix/store btrfs ro,noatime,subvol=/nix 0 0
tmpfs /tmp tmpfs rw 0 0
/dev/nvme0n1p1 /boot vfat rw 0 0
/dev/sda1 /home/me/Steam\\040Library btrfs rw 0 0
/dev/loop0 /mnt/image squashfs ro 0 0
";

#[test]
fn every_writable_disk_counts_once_at_its_place_nearest_to_the_root() -> Result<(), ProcError> {
    let mounts = Vec::<MountEntry>::from_read(MOUNTS.as_bytes())?;
    let roots = disk_roots(&mounts);
    assert_eq!(
        roots,
        [PathBuf::from("/"), PathBuf::from("/home/me/Steam Library")]
    );
    Ok(())
}

#[test]
fn a_disk_is_named_after_its_folder_and_the_root_is_the_system() {
    assert_eq!(name_of(Path::new("/")), "System");
    assert_eq!(name_of(Path::new("/home/me/Stuff")), "Stuff");
}
