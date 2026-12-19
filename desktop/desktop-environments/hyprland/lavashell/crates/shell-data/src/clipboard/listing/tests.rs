// SPDX-License-Identifier: GPL-3.0-only
use super::{ClipboardEntry, EntryContent, EntryId, Picture, PictureFormat, entries};
use std::num::ParseIntError;

fn text(id: &str, preview: &str) -> Result<ClipboardEntry, ParseIntError> {
    Ok(ClipboardEntry {
        id: id.parse()?,
        content: EntryContent::Text(preview.to_owned()),
    })
}

#[test]
fn text_lines_keep_their_order_and_preview() -> Result<(), ParseIntError> {
    let listed = "412\tsystemctl --user restart hyprland-shell.service\n\
                  409\tHat jemand schon das neue Hyprland ausprobiert? Bei mir crasht es…\n";
    assert_eq!(
        entries(listed.as_bytes()),
        [
            text("412", "systemctl --user restart hyprland-shell.service")?,
            text(
                "409",
                "Hat jemand schon das neue Hyprland ausprobiert? Bei mir crasht es…"
            )?,
        ]
    );
    Ok(())
}

#[test]
fn a_picture_line_becomes_a_picture_with_format_size_and_bytes() -> Result<(), ParseIntError> {
    let listed = b"411\t[[ binary data 2 MiB png 3440x1440 ]]\n398\t[[ binary data 412 KiB jpeg 1200x800 ]]\n";
    assert_eq!(
        entries(listed),
        [
            ClipboardEntry {
                id: "411".parse()?,
                content: EntryContent::Picture(Picture {
                    format: PictureFormat::Png,
                    width: 3440,
                    height: 1440,
                    approximate_bytes: 2 * 1024 * 1024,
                }),
            },
            ClipboardEntry {
                id: "398".parse()?,
                content: EntryContent::Picture(Picture {
                    format: PictureFormat::Jpeg,
                    width: 1200,
                    height: 800,
                    approximate_bytes: 412 * 1024,
                }),
            },
        ]
    );
    Ok(())
}

#[test]
fn a_picture_line_cliphist_cannot_have_written_stays_text() -> Result<(), ParseIntError> {
    let preview = "[[ binary data 2 MiB webp 3440x1440 ]]";
    assert_eq!(
        entries(format!("7\t{preview}").as_bytes()),
        [text("7", preview)?]
    );
    Ok(())
}

#[test]
fn malformed_lines_are_skipped_and_the_rest_stays() -> Result<(), ParseIntError> {
    let listed = b"no id here\nabc\tnot a number\n\n395\tAC:80:0A:3B:5E:11\n";
    assert_eq!(entries(listed), [text("395", "AC:80:0A:3B:5E:11")?]);
    Ok(())
}

#[test]
fn bytes_that_are_no_text_are_shown_with_replacement_characters() -> Result<(), ParseIntError> {
    let listed = b"5\tcaf\xff\n";
    assert_eq!(entries(listed), [text("5", "caf\u{fffd}")?]);
    Ok(())
}

#[test]
fn an_entry_id_reads_back_as_the_number_cliphist_gave() -> Result<(), ParseIntError> {
    let id: EntryId = "412".parse()?;
    assert_eq!(id.to_string(), "412");
    Ok(())
}
