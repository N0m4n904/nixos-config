// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::meter::{self, MeterTone};
use super::text::Piece;
use super::{COLUMN_WIDTH, Canvas, text};
use hyprland_glass::tint;
use hyprland_glass_text::GlassStyle;
use hyprland_shell_data::disks::Disk;
use hyprland_shell_data::quantity::{BytesPerSecond, Celsius, Fraction, ReadableRate, Usage};
use hyprland_shell_data::vitals::{Heat, Vitals};
use lavashell::prelude::*;

pub const COUNT: u8 = 5;
const TOP: Dp = Dp::new(164.0);
const BOTTOM: Dp = Dp::new(56.0);
const LABEL_BASELINE: Dp = Dp::new(152.0);
const NUMBER_BASELINE: Dp = Dp::new(103.0);
const METER_TOP: Dp = Dp::new(88.0);
const DETAIL_BASELINE: Dp = Dp::new(61.0);
const UNIT_GAP: Dp = Dp::new(8.0);
const ARROW_GAP: Dp = Dp::new(6.0);
const DETAIL_GAP: Dp = Dp::new(10.0);
// Product choice: from here on the meter of the fullest disk warns.
const NEARLY_FULL_PERCENT: f64 = 90.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ColumnContent {
    label: &'static str,
    arrow: Option<&'static str>,
    number: Option<String>,
    unit: Option<&'static str>,
    meter: Option<(Fraction, MeterTone)>,
    details: Vec<Detail>,
}

#[derive(Clone, Debug, PartialEq)]
struct Detail {
    text: String,
    ink: Color,
}

pub fn contents(vitals: Option<&Vitals>, fullest_disk: Option<&Disk>) -> Vec<ColumnContent> {
    let Some(vitals) = vitals else {
        return Vec::new();
    };
    let columns = [
        Some(processor(vitals)),
        graphics(vitals),
        vitals.memory.map(memory),
        Some(network(vitals)),
        fullest_disk.map(disk),
    ];
    columns.into_iter().flatten().collect()
}

pub fn area(left: Dp, bottom: Dp) -> Rect {
    Rect {
        x: left,
        y: bottom - TOP,
        width: COLUMN_WIDTH,
        height: TOP - BOTTOM,
    }
}

pub fn compose(ui: &mut Ui, canvas: &Canvas<'_>, left: Dp, content: &ColumnContent) {
    let label = Piece::new(content.label, text::LABEL);
    canvas.write(ui, "label", left, LABEL_BASELINE, [label]);
    if let Some(number) = &content.number {
        let arrow = content.arrow.map(|arrow| Piece::new(arrow, text::UNIT));
        let number = if arrow.is_some() {
            Piece {
                gap: ARROW_GAP,
                ..Piece::new(number, text::NUMBER_BESIDE_ARROW)
            }
        } else {
            Piece::new(number, text::NUMBER)
        };
        let unit = content.unit.map(|unit| Piece {
            gap: UNIT_GAP,
            ..Piece::new(unit, text::UNIT)
        });
        let pieces = arrow.into_iter().chain([number]).chain(unit);
        canvas.write(ui, "number", left, NUMBER_BASELINE, pieces);
    }
    let corner = Point::new(left, canvas.bottom - METER_TOP);
    meter::compose(ui, corner, COLUMN_WIDTH, content.meter);
    let details = content.details.iter().enumerate();
    let pieces = details.map(|(place, Detail { text, ink })| Piece {
        gap: if place == 0 { Dp::ZERO } else { DETAIL_GAP },
        ..Piece::new(
            text,
            GlassStyle {
                ink: *ink,
                ..text::LABEL
            },
        )
    });
    canvas.write(ui, "details", left, DETAIL_BASELINE, pieces);
}

fn processor(vitals: &Vitals) -> ColumnContent {
    let temperature =
        (vitals.cpu_temperature).map(|temperature| degrees(temperature, Heat::of_cpu(temperature)));
    let frequency = (vitals.frequency).map(|frequency| Detail::plain(frequency.to_string()));
    ColumnContent {
        label: "CPU",
        arrow: None,
        number: vitals.cpu_load.map(percent),
        unit: None,
        meter: vitals.cpu_load.map(plain_meter),
        details: temperature.into_iter().chain(frequency).collect(),
    }
}

fn graphics(vitals: &Vitals) -> Option<ColumnContent> {
    if vitals.gpu_load.is_none() && vitals.gpu_temperature.is_none() {
        return None;
    }
    let temperature =
        (vitals.gpu_temperature).map(|temperature| degrees(temperature, Heat::of_gpu(temperature)));
    let memory = vitals.gpu_memory.and_then(amounts);
    Some(ColumnContent {
        label: "GPU",
        arrow: None,
        number: vitals.gpu_load.map(percent),
        unit: None,
        meter: vitals.gpu_load.map(plain_meter),
        details: temperature.into_iter().chain(memory).collect(),
    })
}

fn memory(memory: Usage) -> ColumnContent {
    ColumnContent {
        label: "Memory",
        arrow: None,
        number: Some(percent(memory.share())),
        unit: None,
        meter: Some(plain_meter(memory.share())),
        details: amounts(memory).into_iter().collect(),
    }
}

fn network(vitals: &Vitals) -> ColumnContent {
    let downstream = vitals.downstream.map(BytesPerSecond::readable);
    let upstream = vitals.upstream.map(BytesPerSecond::readable);
    ColumnContent {
        label: "Network",
        arrow: Some("↓"),
        number: downstream.map(ReadableRate::number),
        unit: downstream.map(ReadableRate::unit),
        meter: None,
        details: (upstream.into_iter())
            .map(|upstream| Detail::plain(format!("↑ {upstream}")))
            .collect(),
    }
}

fn disk(disk: &Disk) -> ColumnContent {
    let share = disk.usage.share();
    let tone = if share.percent() >= NEARLY_FULL_PERCENT {
        MeterTone::Warning
    } else {
        MeterTone::Plain
    };
    ColumnContent {
        label: "Fullest disk",
        arrow: None,
        number: Some(percent(share)),
        unit: None,
        meter: Some((share, tone)),
        details: vec![Detail::plain(disk.name.clone())],
    }
}

impl Detail {
    fn plain(text: String) -> Self {
        Self {
            text,
            ink: text::PLAIN,
        }
    }
}

fn amounts(memory: Usage) -> Option<Detail> {
    let (used, total) = (memory.used_gibibytes()?, memory.total_gibibytes()?);
    Some(Detail::plain(format!("{used:.1} / {total:.0} GiB")))
}

fn degrees(temperature: Celsius, heat: Heat) -> Detail {
    Detail {
        text: format!("{:.0} °C", temperature.degrees()),
        ink: match heat {
            Heat::Usual => text::PLAIN,
            Heat::Hot => tint::AMBER,
            Heat::Critical => tint::RED,
        },
    }
}

fn percent(share: Fraction) -> String {
    format!("{:.0}%", share.percent())
}

fn plain_meter(share: Fraction) -> (Fraction, MeterTone) {
    (share, MeterTone::Plain)
}
