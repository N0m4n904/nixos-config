// SPDX-License-Identifier: GPL-3.0-only
use crate::quantity::{Fraction, Usage};
use std::fs;
use std::path::{Path, PathBuf};

const CARDS: &str = "/sys/class/drm";

/// A graphics card whose driver reports its load the way amdgpu does
/// (<https://docs.kernel.org/gpu/amdgpu/thermal.html>, checked 2026-12-26).
pub struct GraphicsCard {
    device: PathBuf,
}

impl GraphicsCard {
    /// The card with the most memory, which leaves out the one built into the processor.
    pub fn with_most_memory() -> Option<Self> {
        Self::with_most_memory_in(Path::new(CARDS))
    }

    pub fn with_most_memory_in(cards: &Path) -> Option<Self> {
        let entries = fs::read_dir(cards)
            .inspect_err(|failure| log::warn!("the graphics cards cannot be listed: {failure}"))
            .ok()?;
        (entries.filter_map(Result::ok))
            .map(|card| Self {
                device: card.path().join("device"),
            })
            .filter_map(|card| Some((card.number("mem_info_vram_total")?, card)))
            .max_by(|(memory, card), (other_memory, other)| {
                memory
                    .cmp(other_memory)
                    .then(other.device.cmp(&card.device))
            })
            .map(|(_, card)| card)
    }

    pub fn load(&self) -> Option<Fraction> {
        Fraction::of(self.number("gpu_busy_percent")?, 100)
    }

    pub fn memory(&self) -> Option<Usage> {
        Usage::of_bytes(
            self.number("mem_info_vram_used")?,
            self.number("mem_info_vram_total")?,
        )
    }

    fn number(&self, file: &str) -> Option<u64> {
        (fs::read_to_string(self.device.join(file)).ok()?)
            .trim()
            .parse()
            .ok()
    }
}
