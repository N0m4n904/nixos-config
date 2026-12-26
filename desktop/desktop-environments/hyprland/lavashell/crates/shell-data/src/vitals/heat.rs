// SPDX-License-Identifier: GPL-3.0-only
use crate::quantity::Celsius;

const CPU_HOT: Celsius = Celsius::from_millidegrees(80_000);
const CPU_CRITICAL: Celsius = Celsius::from_millidegrees(90_000);
const GPU_HOT: Celsius = Celsius::from_millidegrees(90_000);
const GPU_CRITICAL: Celsius = Celsius::from_millidegrees(100_000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    Usual,
    Hot,
    Critical,
}

impl Heat {
    #[must_use]
    pub fn of_cpu(temperature: Celsius) -> Self {
        Self::between(temperature, CPU_HOT, CPU_CRITICAL)
    }

    #[must_use]
    pub fn of_gpu(temperature: Celsius) -> Self {
        Self::between(temperature, GPU_HOT, GPU_CRITICAL)
    }

    fn between(temperature: Celsius, hot: Celsius, critical: Celsius) -> Self {
        if temperature >= critical {
            Self::Critical
        } else if temperature >= hot {
            Self::Hot
        } else {
            Self::Usual
        }
    }
}
