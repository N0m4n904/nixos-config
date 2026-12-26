// SPDX-License-Identifier: GPL-3.0-only
use hyprland_menu::MenuOpening;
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
            layout: State::new(under_the_bar(
                AxisPlacement::Start(Extent::Content),
                LayerMargins::default(),
            )),
            output,
        }
    }

    pub fn place_under(&self, x: Dp) {
        let output_width = self.output.peek_with(|output| output.size.width);
        let opening = MenuOpening::toward_room(x, output_width);
        match margins(opening) {
            Ok(margins) => (self.layout).set(under_the_bar(opening.placement(), margins)),
            Err(refusal) => log::warn!("a tray menu cannot open at {x:?}: {refusal}"),
        }
    }

    pub(super) fn layout(&self) -> State<LayerLayout> {
        self.layout.clone()
    }
}

fn margins(opening: MenuOpening) -> Result<LayerMargins, NumberError> {
    Ok(LayerMargins {
        top: FiniteDp::try_new(BELOW_BAR)?,
        left: opening.start_margin()?,
        right: opening.end_margin()?,
        ..LayerMargins::default()
    })
}

fn under_the_bar(horizontal: AxisPlacement, margins: LayerMargins) -> LayerLayout {
    LayerLayout {
        margins,
        horizontal,
        vertical: AxisPlacement::Start(Extent::Content),
        exclusive_zone: ExclusiveZone::Reserve(NonNegativeDp::ZERO),
    }
}
