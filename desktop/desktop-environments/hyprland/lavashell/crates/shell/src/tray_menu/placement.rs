// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use lavashell::prelude::*;

const BELOW_BAR: Dp = Dp::new(4.0);

#[derive(Clone)]
pub struct MenuPlacement {
    layout: State<LayerLayout>,
    output: State<MonitorInfo>,
}

impl MenuPlacement {
    pub fn new(output: State<MonitorInfo>) -> Self {
        Self {
            layout: State::new(under_the_bar(AxisPlacement::Start(Extent::Content))),
            output,
        }
    }

    pub fn place_under(&self, x: Dp) {
        let output_width = self.output.peek_with(|output| output.size.width);
        let opening = MenuOpening::toward_room(x, output_width);
        match opening.layout() {
            Ok(layout) => self.layout.set(layout),
            Err(refusal) => log::warn!("a tray menu cannot open at {x:?}: {refusal}"),
        }
    }

    pub(super) fn layout(&self) -> State<LayerLayout> {
        self.layout.clone()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum MenuOpening {
    Rightward { left: Dp },
    Leftward { right: Dp },
}

impl MenuOpening {
    fn toward_room(x: Dp, output_width: Dp) -> Self {
        if x < output_width / 2.0 {
            Self::Rightward { left: x }
        } else {
            Self::Leftward {
                right: output_width - x,
            }
        }
    }

    fn layout(self) -> Result<LayerLayout, NumberError> {
        let top = FiniteDp::try_new(BELOW_BAR)?;
        let (horizontal, margins) = match self {
            Self::Rightward { left } => (
                AxisPlacement::Start(Extent::Content),
                LayerMargins {
                    top,
                    left: FiniteDp::try_new(left)?,
                    ..LayerMargins::default()
                },
            ),
            Self::Leftward { right } => (
                AxisPlacement::End(Extent::Content),
                LayerMargins {
                    top,
                    right: FiniteDp::try_new(right)?,
                    ..LayerMargins::default()
                },
            ),
        };
        Ok(LayerLayout {
            margins,
            ..under_the_bar(horizontal)
        })
    }
}

fn under_the_bar(horizontal: AxisPlacement) -> LayerLayout {
    LayerLayout {
        margins: LayerMargins::default(),
        horizontal,
        vertical: AxisPlacement::Start(Extent::Content),
        exclusive_zone: ExclusiveZone::Reserve(NonNegativeDp::ZERO),
    }
}
