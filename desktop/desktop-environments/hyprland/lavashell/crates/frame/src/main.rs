// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use lavashell::prelude::*;

const APP_ID: &str = "dev.anleitner.hyprland-frame";

fn main() -> Result<(), FrameError> {
    let mut app = App::new();
    let frame = Window::new("Window frame", APP_ID).transparent(true);
    app.window(frame, |_ui| {})?;
    Ok(lavashell::run(app)?)
}

#[derive(Debug, thiserror::Error)]
enum FrameError {
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
}
