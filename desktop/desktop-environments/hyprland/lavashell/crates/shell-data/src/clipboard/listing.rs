// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::quantity::{BYTES_PER_KIBIBYTE, BYTES_PER_MEBIBYTE};
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

// cliphist writes one entry per line, its id and a tab before the preview.
// https://github.com/sentriz/cliphist/blob/v0.7.0/cliphist.go (checked 2026-12-19)
const LINE_END: u8 = b'\n';
const FIELD_SEPARATOR: char = '\t';
const PICTURE_START: &str = "[[ binary data ";
const PICTURE_END: &str = " ]]";
const PICTURE_FIELD_SEPARATOR: char = ' ';
const DIMENSION_SEPARATOR: char = 'x';

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(u64);

impl FromStr for EntryId {
    type Err = ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardEntry {
    pub id: EntryId,
    pub content: EntryContent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    Text(String),
    Picture(Picture),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    pub format: PictureFormat,
    pub width: u32,
    pub height: u32,
    pub approximate_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureFormat {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Tiff,
}

pub(super) fn entries(listed: &[u8]) -> Vec<ClipboardEntry> {
    (listed.split(|&byte| byte == LINE_END))
        .filter(|line| !line.is_empty())
        .filter_map(|line| entry(&String::from_utf8_lossy(line)))
        .collect()
}

fn entry(line: &str) -> Option<ClipboardEntry> {
    let Some((id, preview)) = line.split_once(FIELD_SEPARATOR) else {
        log::debug!("cliphist listed a line without an entry id: {line}");
        return None;
    };
    let id = (id.parse())
        .inspect_err(|failure| log::debug!("cliphist listed the entry id {id}: {failure}"))
        .ok()?;
    let content = picture(preview).map_or_else(
        || EntryContent::Text(preview.to_owned()),
        EntryContent::Picture,
    );
    Some(ClipboardEntry { id, content })
}

fn picture(preview: &str) -> Option<Picture> {
    let description = preview
        .strip_prefix(PICTURE_START)?
        .strip_suffix(PICTURE_END)?;
    let fields: Vec<&str> = description.split(PICTURE_FIELD_SEPARATOR).collect();
    let &[amount, unit, format, dimensions] = fields.as_slice() else {
        return None;
    };
    let (width, height) = dimensions.split_once(DIMENSION_SEPARATOR)?;
    Some(Picture {
        format: picture_format(format)?,
        width: width.parse().ok()?,
        height: height.parse().ok()?,
        approximate_bytes: amount.parse::<u64>().ok()?.checked_mul(bytes_per(unit)?)?,
    })
}

fn bytes_per(unit: &str) -> Option<u64> {
    match unit {
        "B" => Some(1),
        "KiB" => Some(BYTES_PER_KIBIBYTE),
        "MiB" => Some(BYTES_PER_MEBIBYTE),
        _ => None,
    }
}

fn picture_format(name: &str) -> Option<PictureFormat> {
    match name {
        "png" => Some(PictureFormat::Png),
        "jpeg" => Some(PictureFormat::Jpeg),
        "gif" => Some(PictureFormat::Gif),
        "bmp" => Some(PictureFormat::Bmp),
        "tiff" => Some(PictureFormat::Tiff),
        _ => None,
    }
}
