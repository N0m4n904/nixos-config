// SPDX-License-Identifier: GPL-3.0-only
//! The glass of the bar: it runs out of the right part to the left as a thin stream behind a round
//! head, then fills up.
mod stream;

use super::BAR_HEIGHT;
use hyprland_glass as glass;
use lavashell::prelude::*;
use std::time::Duration;
use stream::Stream;

const MELTING_DISTANCE: Dp = Dp::new(13.0);
const CONTENTS_SHIFT: Dp = Dp::new(26.0);

struct Motion {
    opening: Tween,
    closing: Tween,
}

pub struct Pour {
    travel: Deferred<f64>,
    fill: Deferred<f64>,
    contents: Option<Animation<f64>>,
}

impl Pour {
    pub fn animate(ui: &mut Ui, open: bool) -> Self {
        let target = if open { 1.0 } else { 0.0 };
        let mut follow = |key: &'static str, motion: Motion| {
            let tween = if open { motion.opening } else { motion.closing };
            ui.animate(key, target, tween)
                .inspect_err(|failure| log::warn!("the {key} of the bar cannot move: {failure}"))
                .ok()
        };
        let still = || Deferred::from(target);
        Self {
            travel: (follow("travel", travel()).as_ref()).map_or_else(still, Deferred::from),
            fill: (follow("fill", fill()).as_ref()).map_or_else(still, Deferred::from),
            contents: follow("contents", contents()),
        }
    }

    /// How the parts of the bar look that only an open bar shows.
    pub fn contents_look(&self) -> Modifier {
        let Some(shown) = &self.contents else {
            return Modifier::new();
        };
        let progress = Deferred::<f64>::from(shown);
        let shift = Deferred::<f64>::from(shown).map(|shown| CONTENTS_SHIFT * (1.0 - shown));
        Modifier::new()
            .shown_when(progress.map(|shown| shown > 0.0))
            .offset(shift, Dp::ZERO)
            .animated_opacity(shown.clone())
    }

    /// Draws the glass across the bar, always beneath its right part.
    pub fn compose_glass(&self, ui: &mut Ui, bar_width: Dp, right_part: &NodeRef) {
        let stream = (self.travel.zip(&self.fill)).zip(&right_part.width()).map(
            move |((travel, fill), right_part)| Stream::at(travel, fill, bar_width, right_part),
        );
        let group = Modifier::new()
            .fill_max_width()
            .height(BAR_HEIGHT)
            .material_group(
                glass::bar(WindowActivation::Active, BAR_HEIGHT),
                MELTING_DISTANCE,
            );
        ui.stack(group, |ui| {
            for part in [Stream::head, Stream::neck, Stream::source] {
                let shape = stream.map(part);
                let island = Modifier::new()
                    .width(shape.map(|rect| rect.width))
                    .height(shape.map(|rect| rect.height))
                    .offset(shape.map(|rect| rect.x), shape.map(|rect| rect.y))
                    .island(Corners::all(BAR_HEIGHT / 2.0));
                ui.stack(island, |_| {});
            }
        });
    }
}

fn travel() -> Motion {
    Motion {
        opening: tween(Duration::ZERO, Duration::from_millis(590)),
        closing: tween(Duration::from_millis(120), Duration::from_millis(440)),
    }
}

fn fill() -> Motion {
    Motion {
        opening: tween(Duration::from_millis(380), Duration::from_millis(320)),
        closing: tween(Duration::from_millis(40), Duration::from_millis(240)),
    }
}

fn contents() -> Motion {
    Motion {
        opening: tween(Duration::from_millis(520), Duration::from_millis(240)),
        closing: tween(Duration::ZERO, Duration::from_millis(130)),
    }
}

fn tween(delay: Duration, duration: Duration) -> Tween {
    Tween::new(duration)
        .delay(delay)
        .easing(Easing::Smooth)
        .preserve_velocity(false)
}
