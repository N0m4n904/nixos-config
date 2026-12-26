// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Pairs two presses on the same shortcut that follow each other quickly.
#[derive(Default)]
pub struct DoublePress(Option<(PathBuf, Instant)>);

impl DoublePress {
    pub fn completes(&mut self, file: &Path, now: Instant, within: Duration) -> bool {
        let paired = (self.0.take()).is_some_and(|(pressed, at)| {
            pressed == file && now.saturating_duration_since(at) < within
        });
        if !paired {
            self.0 = Some((file.to_owned(), now));
        }
        paired
    }
}
