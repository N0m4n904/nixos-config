// SPDX-License-Identifier: GPL-3.0-only
use crate::frame_geometry::{BAR_HEIGHT, LENS_HEIGHT};
use crate::framed_windows::{FRAME_APP_ID, FramedWindows};
use crate::glass;
use crate::window_commands::WindowCommand;
use hyprland_ipc::WindowAddress;
use lavashell::prelude::*;
use std::sync::mpsc::SyncSender;

const OPENING_WIDTH: Dp = Dp::new(640.0);
const BUTTON_GAP: Dp = Dp::new(7.0);

#[derive(Clone)]
pub struct TitleBars {
    pub windows: State<FramedWindows>,
    pub commands: SyncSender<WindowCommand>,
    pub icons: WindowButtonIcons,
    pub window_rounding: Dp,
}

#[derive(Clone, Copy)]
pub struct WindowButtonIcons {
    pub minimize: &'static Icon,
    pub maximize: &'static Icon,
    pub restore: &'static Icon,
    pub close: &'static Icon,
}

impl TitleBars {
    pub fn window_for(&self, address: WindowAddress) -> (Window, impl FnMut(&mut Ui) + use<>) {
        let pointer = State::new(InteractionState::default());
        let reach = pointer.clone();
        let input = WindowShape::rounded_rect(move |size| {
            let height = if is_open(&reach) {
                BAR_HEIGHT
            } else {
                LENS_HEIGHT
            };
            Some((Rect::new(Dp::ZERO, Dp::ZERO, size.width, height), Dp::ZERO))
        });
        let window = Window::new(address.to_string(), FRAME_APP_ID)
            .size(OPENING_WIDTH, BAR_HEIGHT)
            .transparent(true)
            .background_blur(BackgroundBlur::Backdrops)
            .shape(input.input_only());
        let bars = self.clone();
        (window, move |ui: &mut Ui| {
            bars.compose(ui, address, &pointer);
        })
    }

    fn compose(&self, ui: &mut Ui, address: WindowAddress, pointer: &State<InteractionState>) {
        let Some(title) = (self.windows).with(|windows| windows.title(address).map(str::to_owned))
        else {
            return;
        };
        let window = ui.local(&WINDOW);
        let maximized = window
            .as_ref()
            .is_some_and(|window| window.state().maximized);
        let open = is_open(pointer);
        let top = if maximized {
            Dp::ZERO
        } else {
            self.window_rounding
        };
        let glass = Modifier::new()
            .track_interaction(pointer.clone())
            .window_region(WindowRegion::Drag)
            .fill_max_width()
            .height(if open { BAR_HEIGHT } else { LENS_HEIGHT })
            .transition(Transition::new(glass::opening_motion()))
            .material(glass::bar(), Corners::new(top, top, Dp::ZERO, Dp::ZERO))
            .align_items(Align::Center)
            .padding_xy(BUTTON_GAP, Dp::ZERO);
        ui.row(glass, |ui| {
            if open {
                self.compose_open(ui, address, title, window.as_ref(), maximized);
            } else {
                compose_grip(ui);
            }
        });
    }

    fn compose_open(
        &self,
        ui: &mut Ui,
        address: WindowAddress,
        title: String,
        window: Option<&WindowHandle>,
        maximized: bool,
    ) {
        ui.space(Modifier::new().weight(1.0));
        let heading = Modifier::new()
            .weight_up_to(2.0)
            .max_lines(1)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(glass::INK);
        ui.text(title, heading);
        ui.row(Modifier::new().weight(1.0).gap(BUTTON_GAP), |ui| {
            ui.space(Modifier::new().weight(1.0));
            let commands = self.commands.clone();
            compose_button(
                ui,
                self.icons.minimize,
                "Minimize",
                glass::button(),
                move || {
                    send(&commands, WindowCommand::Minimize(address));
                },
            );
            let (icon, name) = if maximized {
                (self.icons.restore, "Restore")
            } else {
                (self.icons.maximize, "Maximize")
            };
            let window = window.cloned();
            compose_button(ui, icon, name, glass::button(), move || {
                request_maximized(window.as_ref(), !maximized);
            });
            let commands = self.commands.clone();
            compose_button(
                ui,
                self.icons.close,
                "Close",
                glass::hovered_close_button(),
                move || {
                    send(&commands, WindowCommand::Close(address));
                },
            );
        });
    }
}

fn is_open(pointer: &State<InteractionState>) -> bool {
    pointer.with(|interaction| interaction.pointer.is_hovered_within())
}

fn compose_grip(ui: &mut Ui) {
    ui.space(Modifier::new().weight(1.0));
    let grip = Modifier::new()
        .size(glass::GRIP_SIZE.width, glass::GRIP_SIZE.height)
        .material(glass::grip(), Corners::all(glass::GRIP_SIZE.height / 2.0));
    ui.space(grip);
    ui.space(Modifier::new().weight(1.0));
}

fn compose_button(
    ui: &mut Ui,
    icon: &'static Icon,
    name: &'static str,
    hovered: Material,
    action: impl FnMut() + 'static,
) {
    let round = Corners::all(glass::BUTTON_DIAMETER / 2.0);
    let looks = StateStyles::new(move |state| {
        let material = if state.pointer.is_hovered() {
            hovered.clone()
        } else {
            glass::button()
        };
        InteractionAppearance::default().material(material, round)
    })
    .motion(glass::opening_motion());
    let control = Modifier::new()
        .padding((glass::BUTTON_DIAMETER - glass::BUTTON_ICON_SIZE) / 2.0)
        .state_styles(looks)
        .accessible_name(name)
        .color(glass::INK);
    let options = IconOptions {
        size: Some(glass::BUTTON_ICON_SIZE),
        ..IconOptions::default()
    };
    ui.icon_button(icon, options, control, action);
}

fn send(commands: &SyncSender<WindowCommand>, command: WindowCommand) {
    if let Err(refusal) = commands.send(command) {
        log::error!("{command:?} cannot be carried out: {refusal}");
    }
}

fn request_maximized(window: Option<&WindowHandle>, maximized: bool) {
    let Some(window) = window else {
        return;
    };
    match window.request(WindowRequest::SetMaximized(maximized)) {
        Ok(()) | Err(WindowRequestRefusal::WindowClosed) => {}
        Err(refusal @ WindowRequestRefusal::NotOffered(_)) => {
            log::warn!("the window cannot be maximized or restored: {refusal}");
        }
    }
}
