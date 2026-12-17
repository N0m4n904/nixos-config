// SPDX-License-Identifier: GPL-3.0-only
use crate::framed_windows::{FRAME_APP_ID, FramedWindows};
use hyprland_ipc::WindowAddress;
use lavashell::prelude::*;
use std::sync::mpsc::SyncSender;

const HEIGHT: Dp = Dp::new(32.0);
const OPENING_WIDTH: Dp = Dp::new(640.0);
const BACKGROUND: Color = Color::rgba(0x1c_1c_1e, 0xb8);
const INK: Color = Color::rgb(0xf2_f2_f7);

#[derive(Clone)]
pub struct TitleBars {
    pub windows: State<FramedWindows>,
    pub closes: SyncSender<WindowAddress>,
    pub close_icon: &'static Icon,
}

impl TitleBars {
    pub fn window_for(&self, address: WindowAddress) -> (Window, impl FnMut(&mut Ui) + use<>) {
        let window = Window::new(address.to_string(), FRAME_APP_ID)
            .size(OPENING_WIDTH, HEIGHT)
            .transparent(true);
        let bars = self.clone();
        (window, move |ui: &mut Ui| bars.compose(ui, address))
    }

    fn compose(&self, ui: &mut Ui, address: WindowAddress) {
        let Some(title) = (self.windows).with(|windows| windows.title(address).map(str::to_owned))
        else {
            return;
        };
        let bar = Modifier::new()
            .window_region(WindowRegion::Drag)
            .fill_max_width()
            .height(HEIGHT)
            .align_items(Align::Center)
            .gap(8.dp())
            .padding_xy(12.dp(), Dp::ZERO)
            .background(BACKGROUND);
        ui.row(bar, |ui| {
            ui.text(title, Modifier::new().weight(1.0).max_lines(1).color(INK));
            let closes = self.closes.clone();
            let close = move || {
                if let Err(refusal) = closes.send(address) {
                    log::error!("the window {address} cannot be closed: {refusal}");
                }
            };
            let control = Modifier::new().accessible_name("Close").color(INK);
            ui.icon_button(self.close_icon, IconOptions::default(), control, close);
        });
    }
}
