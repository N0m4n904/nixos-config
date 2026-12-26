// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::bar::BAR_HEIGHT;
use lavashell::prelude::{Dp, Rect};

const HEAD_WIDTH: Dp = Dp::new(190.0);
/// How deep the resting head lies inside the source: shapes with a common corner would swell there.
const DEPTH: Dp = Dp::new(40.0);
const THIN: Dp = Dp::new(14.0);
/// How far the head runs until the neck behind it is thin.
const THINNING_WAY: Dp = Dp::new(160.0);
/// How deep the neck reaches into the head, so both melt.
const OVERLAP: Dp = Dp::new(32.0);

/// The shapes the glass melts together from, all inside the source while the bar is closed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub head: Rect,
    pub neck: Rect,
    pub source: Rect,
}

impl Stream {
    /// `travel` moves the head from the source to the left end, `fill` widens the neck.
    pub fn at(travel: f64, fill: f64, bar_width: Dp, source_width: Dp) -> Self {
        let source_left = bar_width - source_width;
        let rest_left = source_left + DEPTH;
        let head_left = rest_left * (1.0 - travel);
        let thinned = ((rest_left - head_left) / THINNING_WAY).clamp(0.0, 1.0);
        let rest_width = (source_width - DEPTH * 2.0).clamp(BAR_HEIGHT, HEAD_WIDTH);
        let head_width = rest_width + (HEAD_WIDTH - rest_width) * thinned;
        let neck_height = BAR_HEIGHT - (BAR_HEIGHT - THIN) * (thinned * (1.0 - fill));
        let neck_left = head_left + OVERLAP;
        let neck_width = (rest_left - neck_left).max(BAR_HEIGHT);
        Self {
            head: Rect::new(
                head_left,
                Dp::ZERO,
                head_width.min(bar_width - head_left),
                BAR_HEIGHT,
            ),
            neck: Rect::new(
                neck_left,
                (BAR_HEIGHT - neck_height) / 2.0,
                neck_width.min(bar_width - neck_left),
                neck_height,
            ),
            source: Rect::new(source_left, Dp::ZERO, source_width, BAR_HEIGHT),
        }
    }

    pub fn head(self) -> Rect {
        self.head
    }

    pub fn neck(self) -> Rect {
        self.neck
    }

    pub fn source(self) -> Rect {
        self.source
    }
}
