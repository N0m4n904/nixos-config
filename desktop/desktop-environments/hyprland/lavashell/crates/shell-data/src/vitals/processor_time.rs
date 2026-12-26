// SPDX-License-Identifier: GPL-3.0-only
use crate::quantity::Fraction;
use procfs::{CpuTime, CurrentSI, KernelStats};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcessorTime {
    pub busy: u64,
    pub idle: u64,
}

impl ProcessorTime {
    pub fn now() -> Option<Self> {
        KernelStats::current()
            .ok()
            .map(|stats| (&stats.total).into())
    }

    pub fn busy_share_since(self, earlier: Self) -> Option<Fraction> {
        let busy = self.busy.checked_sub(earlier.busy)?;
        let idle = self.idle.checked_sub(earlier.idle)?;
        Fraction::of(busy, busy.checked_add(idle)?)
    }
}

// The kernel already counts the time of guests as user time
// (https://docs.kernel.org/filesystems/proc.html, checked 2026-12-26).
impl From<&CpuTime> for ProcessorTime {
    fn from(time: &CpuTime) -> Self {
        let interrupts = [time.irq, time.softirq, time.steal];
        Self {
            busy: time.user
                + time.nice
                + time.system
                + interrupts.into_iter().flatten().sum::<u64>(),
            idle: time.idle + time.iowait.unwrap_or(0),
        }
    }
}
