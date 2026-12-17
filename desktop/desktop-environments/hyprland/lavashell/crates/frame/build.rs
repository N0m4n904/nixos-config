// SPDX-License-Identifier: GPL-3.0-only
use std::env::{self, VarError};
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::path::PathBuf;

fn main() -> Result<(), GeometryError> {
    let lens = height("HYPRLAND_FRAME_LENS_HEIGHT")?;
    let bar = height("HYPRLAND_FRAME_BAR_HEIGHT")?;
    if bar <= lens {
        return Err(GeometryError::BarWithinLens { lens, bar });
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or(GeometryError::NoOutputDirectory)?);
    let constants = format!(
        "pub const LENS_HEIGHT: Dp = Dp::new({lens}.0);\npub const BAR_HEIGHT: Dp = Dp::new({bar}.0);\n"
    );
    fs::write(output.join("frame_geometry.rs"), constants).map_err(GeometryError::Write)
}

fn height(variable: &'static str) -> Result<u16, GeometryError> {
    println!("cargo::rerun-if-env-changed={variable}");
    let text = env::var(variable).map_err(|source| GeometryError::Unset { variable, source })?;
    text.parse().map_err(|source| GeometryError::NotAHeight {
        variable,
        text,
        source,
    })
}

#[derive(Debug, thiserror::Error)]
enum GeometryError {
    #[error("{variable} sizes the title bars and must be set")]
    Unset {
        variable: &'static str,
        #[source]
        source: VarError,
    },
    #[error("{variable} is {text:?}, which is no height in logical pixels")]
    NotAHeight {
        variable: &'static str,
        text: String,
        #[source]
        source: ParseIntError,
    },
    #[error("the bar is {bar} pixels high, so it cannot open out of a {lens} pixel lens")]
    BarWithinLens { lens: u16, bar: u16 },
    #[error("cargo did not name an output directory")]
    NoOutputDirectory,
    #[error("the title bar heights could not be written")]
    Write(#[source] io::Error),
}
