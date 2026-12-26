// SPDX-License-Identifier: GPL-3.0-only
use super::text::{DATE, Piece, TIME};
use super::{Canvas, LEFT};
use jiff::ZonedDateTime;
use lavashell::prelude::*;

const TIME_FORMAT: &str = "%H:%M";
const DATE_FORMAT: &str = "%A %-d %B";
const TIME_BASELINE: Dp = Dp::new(280.0);
const DATE_BASELINE: Dp = Dp::new(210.0);
const TOP: Dp = Dp::new(452.0);
const BOTTOM: Dp = Dp::new(200.0);
const WIDTH: Dp = Dp::new(560.0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockFace {
    time: String,
    date: String,
}

impl ClockFace {
    pub fn at(now: &ZonedDateTime) -> Self {
        Self {
            time: now.strftime(TIME_FORMAT).to_string(),
            date: now.strftime(DATE_FORMAT).to_string(),
        }
    }
}

pub fn area(bottom: Dp) -> Rect {
    Rect {
        x: LEFT,
        y: bottom - TOP,
        width: WIDTH,
        height: TOP - BOTTOM,
    }
}

pub fn compose(ui: &mut Ui, canvas: &Canvas<'_>, face: &ClockFace) {
    let ClockFace { time, date } = face;
    canvas.write(ui, "time", LEFT, TIME_BASELINE, [Piece::new(time, TIME)]);
    canvas.write(ui, "date", LEFT, DATE_BASELINE, [Piece::new(date, DATE)]);
}
