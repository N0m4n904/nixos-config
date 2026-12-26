// SPDX-License-Identifier: GPL-3.0-only
//! The glass of the bar: it runs out of the right part to the left as a thin stream behind a round
//! head, up to the clock or to the left end, then fills up.
mod stream;

use super::{BAR_HEIGHT, BarReach};
use hyprland_glass as glass;
use lavashell::prelude::*;
use std::time::Duration;
use stream::{Banks, Stream};

const MELTING_DISTANCE: Dp = Dp::new(13.0);
const CONTENTS_SHIFT: Dp = Dp::new(26.0);

struct Motion {
    opening: Tween,
    closing: Tween,
}

/// The last change of how far the bar reaches.
#[derive(Clone, Copy)]
struct Turn {
    reach: BarReach,
    outwards: bool,
}

pub struct Pour {
    travel: Deferred<f64>,
    fill: Deferred<f64>,
    clock: Option<Animation<f64>>,
    vitals: Option<Animation<f64>>,
}

impl Pour {
    pub fn animate(ui: &mut Ui, reach: BarReach) -> Self {
        let outwards = runs_outwards(ui, reach);
        let mut follow = |key: &'static str, target: f64, motion: Motion| {
            let tween = if outwards {
                motion.opening
            } else {
                motion.closing
            };
            ui.animate(key, target, tween)
                .inspect_err(|failure| log::warn!("the {key} of the bar cannot move: {failure}"))
                .ok()
        };
        let end = match reach {
            BarReach::RightPart => 0.0,
            BarReach::Clock => stream::AT_CLOCK,
            BarReach::Whole => 1.0,
        };
        let shown_from = |least: BarReach| if reach >= least { 1.0 } else { 0.0 };
        let (clock, vitals) = (shown_from(BarReach::Clock), shown_from(BarReach::Whole));
        let or_still = |animation: Option<Animation<f64>>, target: f64| {
            (animation.as_ref()).map_or_else(|| Deferred::from(target), Deferred::from)
        };
        Self {
            travel: or_still(follow("travel", end, travel()), end),
            fill: or_still(follow("fill", clock, fill()), clock),
            clock: follow("clock", clock, contents()),
            vitals: follow("vitals", vitals, contents()),
        }
    }

    pub fn clock_look(&self) -> Modifier {
        fading_in(self.clock.as_ref())
    }

    pub fn vitals_look(&self) -> Modifier {
        fading_in(self.vitals.as_ref())
    }

    /// Draws the glass across the bar, always beneath its right part.
    pub fn compose_glass(&self, ui: &mut Ui, bar_width: Dp, right_part: &NodeRef, clock_end: Dp) {
        let stream = (self.travel.zip(&self.fill)).zip(&right_part.width()).map(
            move |((travel, fill), source_width)| {
                let banks = Banks {
                    bar_width,
                    source_width,
                    clock_end,
                };
                Stream::at(travel, fill, banks)
            },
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

fn runs_outwards(ui: &mut Ui, reach: BarReach) -> bool {
    let turn = ui.state("turn", || Turn {
        reach,
        outwards: true,
    });
    let earlier = turn.peek();
    if earlier.reach == reach {
        return earlier.outwards;
    }
    let outwards = reach > earlier.reach;
    turn.set(Turn { reach, outwards });
    outwards
}

/// How a part of the bar looks that only shows once the glass has reached it.
fn fading_in(shown: Option<&Animation<f64>>) -> Modifier {
    let Some(shown) = shown else {
        return Modifier::new();
    };
    let progress = Deferred::<f64>::from(shown);
    let shift = Deferred::<f64>::from(shown).map(|shown| CONTENTS_SHIFT * (1.0 - shown));
    Modifier::new()
        .shown_when(progress.map(|shown| shown > 0.0))
        .offset(shift, Dp::ZERO)
        .animated_opacity(shown.clone())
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
