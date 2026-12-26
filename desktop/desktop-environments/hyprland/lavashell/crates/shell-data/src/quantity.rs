// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use num_traits::ToPrimitive;
use std::fmt;
use std::time::Duration;

const MILLIDEGREES_PER_DEGREE: f64 = 1000.0;
const PARTS_PER_MILLION: u32 = 1_000_000;
const MEGAHERTZ_PER_GIGAHERTZ: f64 = 1000.0;
const BITS_PER_KILOBIT: u64 = 1000;
const BITS_PER_MEGABIT: u64 = 1_000_000;
const BYTES_PER_KILOBYTE: u64 = 1_000;
const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const TENTHS: u64 = 10;
pub const BYTES_PER_KIBIBYTE: u64 = 1024;
pub const BYTES_PER_MEBIBYTE: u64 = BYTES_PER_KIBIBYTE * BYTES_PER_KIBIBYTE;
const BYTES_PER_GIBIBYTE: u64 = BYTES_PER_MEBIBYTE * BYTES_PER_KIBIBYTE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Celsius {
    millidegrees: i32,
}

impl Celsius {
    #[must_use]
    pub const fn from_millidegrees(millidegrees: i32) -> Self {
        Self { millidegrees }
    }

    #[must_use]
    pub fn degrees(self) -> f64 {
        f64::from(self.millidegrees) / MILLIDEGREES_PER_DEGREE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fraction {
    parts_per_million: u32,
}

impl Fraction {
    #[must_use]
    pub fn of(part: u64, whole: u64) -> Option<Self> {
        if whole == 0 || part > whole {
            return None;
        }
        let parts = u128::from(part) * u128::from(PARTS_PER_MILLION) / u128::from(whole);
        u32::try_from(parts)
            .ok()
            .map(|parts_per_million| Self { parts_per_million })
    }

    #[must_use]
    pub fn from_unit(unit: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&unit) {
            return None;
        }
        let parts = (unit * f64::from(PARTS_PER_MILLION)).round().to_u32()?;
        Some(Self {
            parts_per_million: parts,
        })
    }

    #[must_use]
    pub fn part_of(self, whole: u32) -> Option<u32> {
        let part =
            u64::from(whole) * u64::from(self.parts_per_million) / u64::from(PARTS_PER_MILLION);
        u32::try_from(part).ok()
    }

    #[must_use]
    pub fn unit(self) -> f64 {
        f64::from(self.parts_per_million) / f64::from(PARTS_PER_MILLION)
    }

    #[must_use]
    pub fn percent(self) -> f64 {
        self.unit() * 100.0
    }
}

/// How many of the bytes of a memory or a disk are in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    used: u64,
    total: u64,
    share: Fraction,
}

impl Usage {
    #[must_use]
    pub fn of_bytes(used: u64, total: u64) -> Option<Self> {
        Some(Self {
            used,
            total,
            share: Fraction::of(used, total)?,
        })
    }

    #[must_use]
    pub const fn share(self) -> Fraction {
        self.share
    }

    #[must_use]
    pub fn used_gibibytes(self) -> Option<f64> {
        gibibytes(self.used)
    }

    #[must_use]
    pub fn total_gibibytes(self) -> Option<f64> {
        gibibytes(self.total)
    }
}

fn gibibytes(bytes: u64) -> Option<f64> {
    Some(bytes.to_f64()? / BYTES_PER_GIBIBYTE.to_f64()?)
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Gigahertz(f64);

impl fmt::Display for Gigahertz {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(text, "{:.2} GHz", self.0)
    }
}

impl Gigahertz {
    #[must_use]
    pub fn from_megahertz(megahertz: f64) -> Self {
        Self(megahertz / MEGAHERTZ_PER_GIGAHERTZ)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BytesPerSecond(u64);

impl BytesPerSecond {
    #[must_use]
    pub fn over(bytes: u64, elapsed: Duration) -> Option<Self> {
        let nanoseconds = elapsed.as_nanos();
        if nanoseconds == 0 {
            return None;
        }
        let per_second = u128::from(bytes) * Duration::from_secs(1).as_nanos() / nanoseconds;
        u64::try_from(per_second).ok().map(Self)
    }

    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }

    #[must_use]
    pub fn readable(self) -> ReadableRate {
        let (unit_bytes, unit) = if self.0 >= BYTES_PER_MEGABYTE {
            (BYTES_PER_MEGABYTE, "MB/s")
        } else {
            (BYTES_PER_KILOBYTE, "KB/s")
        };
        let tenth = unit_bytes / TENTHS;
        ReadableRate {
            tenths: self.0.saturating_add(tenth / 2) / tenth,
            unit,
        }
    }
}

/// A rate in the unit that suits its size, to a tenth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadableRate {
    tenths: u64,
    unit: &'static str,
}

impl ReadableRate {
    #[must_use]
    pub fn number(self) -> String {
        format!("{}.{}", self.tenths / TENTHS, self.tenths % TENTHS)
    }

    #[must_use]
    pub const fn unit(self) -> &'static str {
        self.unit
    }
}

impl fmt::Display for ReadableRate {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(text, "{} {}", self.number(), self.unit)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BitsPerSecond(u64);

impl BitsPerSecond {
    #[must_use]
    pub fn from_kilobits(kilobits: u32) -> Self {
        Self(u64::from(kilobits) * BITS_PER_KILOBIT)
    }

    #[must_use]
    pub fn from_megabits(megabits: u32) -> Self {
        Self(u64::from(megabits) * BITS_PER_MEGABIT)
    }

    #[must_use]
    pub const fn bits(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Percent(f64);

impl Percent {
    #[must_use]
    pub fn new(value: f64) -> Option<Self> {
        (0.0..=100.0).contains(&value).then_some(Self(value))
    }

    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}
