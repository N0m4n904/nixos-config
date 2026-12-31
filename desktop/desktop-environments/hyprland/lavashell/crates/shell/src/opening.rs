// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::*;
use std::time::Duration;

const FADE: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Closed,
    Open,
    Closing,
}

/// Whether something is open, still on screen while it fades out, or gone.
#[derive(Clone)]
pub struct Opening(State<Stage>);

impl Opening {
    pub fn new() -> Self {
        Self(State::new(Stage::Closed))
    }

    pub fn open(&self) {
        self.0.set_if_changed(Stage::Open);
    }

    pub fn close(&self) {
        if self.peek_open() {
            self.0.set(Stage::Closing);
        }
    }

    pub fn toggle(&self) {
        if self.peek_open() {
            self.close();
        } else {
            self.open();
        }
    }

    pub fn is_open(&self) -> bool {
        self.0.get() == Stage::Open
    }

    pub fn peek_open(&self) -> bool {
        self.0.peek() == Stage::Open
    }

    pub fn is_on_screen(&self) -> bool {
        self.0.get() != Stage::Closed
    }

    fn finish_closing(&self) {
        if self.0.peek() == Stage::Closing {
            self.0.set(Stage::Closed);
        }
    }
}

pub struct OpeningMotion {
    pub fade: Modifier,
    pub growth: Modifier,
    pub has_opened: bool,
}

impl OpeningMotion {
    pub fn of(ui: &mut Ui, opening: &Opening, closed_size: f64) -> Self {
        let open = opening.is_open();
        let shown = |closed| if open { 1.0 } else { closed };
        let spec = Tween::new(FADE).easing(Easing::QuartOut);
        let fade = ui.animate_presence("fade", shown(0.0), 0.0, spec);
        let growth = ui.animate_presence("growth", shown(closed_size), closed_size, spec);
        match fade.and_then(|fade| Ok((fade, growth?))) {
            Ok((fade, growth)) => {
                if fade.is_finished() {
                    opening.finish_closing();
                }
                Self {
                    has_opened: open && fade.is_finished(),
                    fade: Modifier::new().animated_opacity(fade),
                    growth: Modifier::new().animated_shrink(growth),
                }
            }
            Err(failure) => {
                log::warn!("nothing can fade: {failure}");
                opening.finish_closing();
                Self {
                    fade: Modifier::new(),
                    growth: Modifier::new(),
                    has_opened: open,
                }
            }
        }
    }
}
