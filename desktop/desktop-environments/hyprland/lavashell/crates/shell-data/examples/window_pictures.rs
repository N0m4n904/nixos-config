// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use hyprland_ipc::{Instance, InstanceError, RequestError};
use hyprland_shell_data::window_capture::{
    CaptureRunError, CaptureSetupError, PictureBounds, WindowCapture, WindowPicture,
};
use std::env;
use std::fs::File;
use std::io::BufWriter;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const BOUNDS: PictureBounds = PictureBounds {
    width: side(480),
    height: side(270),
};

const fn side(pixels: u32) -> NonZeroU32 {
    match NonZeroU32::new(pixels) {
        Some(side) => side,
        None => NonZeroU32::MIN,
    }
}

fn main() -> ExitCode {
    let Some(directory) = env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: window_pictures <directory for the PNG files>");
        return ExitCode::FAILURE;
    };
    match write_window_pictures(&directory) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn write_window_pictures(directory: &Path) -> Result<(), PicturesFailure> {
    let windows = Instance::from_environment()?.clients()?;
    let mut capture = WindowCapture::connect()?;
    for window in windows.into_iter().map(|client| client.address) {
        match async_io::block_on(capture.capture_window(window, BOUNDS))? {
            Ok(picture) => {
                let file = directory.join(format!("{window}.png"));
                match write_png(&file, &picture) {
                    Ok(()) => println!(
                        "{window}: {}x{} in {}",
                        picture.width,
                        picture.height,
                        file.display()
                    ),
                    Err(failure) => {
                        eprintln!("{window}: {} cannot be written: {failure}", file.display());
                    }
                }
            }
            Err(failure) => eprintln!("{window}: {failure}"),
        }
    }
    Ok(())
}

fn write_png(file: &Path, picture: &WindowPicture) -> Result<(), png::EncodingError> {
    let writer = BufWriter::new(File::create(file).map_err(png::EncodingError::IoError)?);
    let mut encoder = png::Encoder::new(writer, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()?
        .write_image_data(&picture.straight_rgba)
}

#[derive(Debug, thiserror::Error)]
enum PicturesFailure {
    #[error(transparent)]
    Instance(#[from] InstanceError),
    #[error(transparent)]
    ListWindows(#[from] RequestError),
    #[error(transparent)]
    Setup(#[from] CaptureSetupError),
    #[error(transparent)]
    Run(#[from] CaptureRunError),
}
