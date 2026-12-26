// SPDX-License-Identifier: GPL-3.0-only
mod graphics_card;
mod heat;
mod processor_time;
mod sensors;
#[cfg(test)]
mod tests;
mod throughput;

use crate::quantity::{BytesPerSecond, Celsius, Fraction, Gigahertz, Usage};
use async_io::Timer;
use futures_lite::StreamExt;
use graphics_card::GraphicsCard;
pub use heat::Heat;
use processor_time::ProcessorTime;
use procfs::{CpuInfo, Current, Meminfo};
use sensors::Sensor;
use std::fs;
use std::time::{Duration, Instant};
use throughput::Counters;

// The GNOME Vitals extension samples once a second; the bar reads the same.
const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vitals {
    pub cpu_temperature: Option<Celsius>,
    pub gpu_temperature: Option<Celsius>,
    pub cpu_load: Option<Fraction>,
    pub gpu_load: Option<Fraction>,
    pub gpu_memory: Option<Usage>,
    pub memory: Option<Usage>,
    pub frequency: Option<Gigahertz>,
    pub downstream: Option<BytesPerSecond>,
    pub upstream: Option<BytesPerSecond>,
}

pub async fn follow(report: impl Fn(Vitals)) {
    let sensors = sensors::discover().unwrap_or_else(|failure| {
        log::warn!("the temperature sensors cannot be listed: {failure}");
        Vec::new()
    });
    let cpu = sensors::pick(&sensors, sensors::CPU);
    let gpu = sensors::pick(&sensors, sensors::GPU);
    let graphics_card = GraphicsCard::with_most_memory();
    let mut previous: Option<(Instant, Counters)> = None;
    let mut earlier_time = None;
    let mut ticks = Timer::interval(SAMPLE_INTERVAL);
    loop {
        let counters = throughput::counters();
        let now = Instant::now();
        let rates = previous
            .zip(counters)
            .map(|((then, before), after)| throughput::rates(before, after, now - then));
        previous = counters.map(|counters| (now, counters));
        let processor_time = ProcessorTime::now();
        let cpu_load = (earlier_time.zip(processor_time))
            .and_then(|(earlier, later): (ProcessorTime, _)| later.busy_share_since(earlier));
        earlier_time = processor_time;
        report(Vitals {
            cpu_temperature: cpu.and_then(temperature),
            gpu_temperature: gpu.and_then(temperature),
            cpu_load,
            gpu_load: graphics_card.as_ref().and_then(GraphicsCard::load),
            gpu_memory: graphics_card.as_ref().and_then(GraphicsCard::memory),
            memory: memory(),
            frequency: frequency(),
            downstream: rates.and_then(|(down, _)| down),
            upstream: rates.and_then(|(_, up)| up),
        });
        if ticks.next().await.is_none() {
            return;
        }
    }
}

fn temperature(sensor: &Sensor) -> Option<Celsius> {
    let millidegrees = fs::read_to_string(&sensor.input)
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(Celsius::from_millidegrees(millidegrees))
}

fn memory() -> Option<Usage> {
    let memory = Meminfo::current().ok()?;
    let available = memory.mem_available?;
    Usage::of_bytes(memory.mem_total.checked_sub(available)?, memory.mem_total)
}

fn frequency() -> Option<Gigahertz> {
    let cpus = CpuInfo::current().ok()?;
    let clocks: Vec<f64> = (0..cpus.num_cores())
        .filter_map(|core| cpus.get_field(core, "cpu MHz")?.parse().ok())
        .collect();
    let count = u32::try_from(clocks.len())
        .ok()
        .filter(|count| *count > 0)?;
    Some(Gigahertz::from_megahertz(
        clocks.iter().sum::<f64>() / f64::from(count),
    ))
}
