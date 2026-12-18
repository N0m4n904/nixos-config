// SPDX-License-Identifier: GPL-3.0-only
use crate::frame_geometry::{BAR_HEIGHT, LENS_HEIGHT};
use crate::framed_windows::{FRAME_APP_ID, FramedWindows};
use crate::window_commands::WindowCommand;
use hyprland_glass as glass;
use hyprland_ipc::{BarOpening, FrameMode, WindowAddress};
use lavashell::prelude::*;
use std::sync::mpsc::SyncSender;

const OPENING_WIDTH: Dp = Dp::new(640.0);
const BUTTON_GAP: Dp = Dp::new(7.0);
const GRIP_SIZE: Size = Size::new(Dp::new(56.0), Dp::new(4.0));
const BUTTON_DIAMETER: Dp = Dp::new(24.0);
const BUTTON_ICON_SIZE: Dp = Dp::new(12.0);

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
        let windows = self.windows.clone();
        let input = WindowShape::rounded_rect(move |size| {
            let height = if is_open(&windows, address, &reach) {
                BAR_HEIGHT
            } else {
                LENS_HEIGHT
            };
            let top = match opening(&windows, address) {
                BarOpening::Upward => size.height - height,
                BarOpening::Downward => Dp::ZERO,
            };
            Some((Rect::new(Dp::ZERO, top, size.width, height), Dp::ZERO))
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
        let state = window.as_ref().map(WindowHandle::state).unwrap_or_default();
        let open = is_open(&self.windows, address, pointer);
        let top = if state.maximized {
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
            .material(
                glass::bar(state.activation, BAR_HEIGHT),
                Corners::new(top, top, Dp::ZERO, Dp::ZERO),
            )
            .align_items(Align::Center)
            .padding_xy(BUTTON_GAP, Dp::ZERO);
        let opening = opening(&self.windows, address);
        let surface = Modifier::new().fill_max_width().height(BAR_HEIGHT);
        ui.column(surface, |ui| {
            if opening == BarOpening::Upward {
                ui.space(Modifier::new().weight(1.0));
            }
            ui.row(glass, |ui| {
                if open {
                    self.compose_open(ui, address, title, window.as_ref(), state);
                } else {
                    compose_grip(ui, state.activation);
                }
            });
            if opening == BarOpening::Downward {
                ui.space(Modifier::new().weight(1.0));
            }
        });
    }

    fn compose_open(
        &self,
        ui: &mut Ui,
        address: WindowAddress,
        title: String,
        window: Option<&WindowHandle>,
        state: WindowState,
    ) {
        let activation = state.activation;
        let buttons = self.buttons(address, window, state);
        let buttons_width = (buttons.iter().map(|_| BUTTON_DIAMETER))
            .reduce(|width, next| width + BUTTON_GAP + next)
            .unwrap_or(Dp::ZERO);
        ui.spacer(buttons_width, Dp::ZERO, Modifier::new());
        let centered = TextStyle {
            alignment: TextAlignment::Center,
            ..ui.local(&TEXT_STYLE)
        };
        let heading = Modifier::new()
            .text_style(centered)
            .weight(1.0)
            .max_lines(1)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(glass::ink(activation));
        ui.text(title, heading);
        ui.row(Modifier::new().gap(BUTTON_GAP), |ui| {
            for button in buttons {
                compose_button(ui, button);
            }
        });
    }

    fn buttons(
        &self,
        address: WindowAddress,
        window: Option<&WindowHandle>,
        state: WindowState,
    ) -> [TitleBarButton; 3] {
        let WindowState {
            maximized,
            activation,
            ..
        } = state;
        let minimize = self.commands.clone();
        let close = self.commands.clone();
        let window = window.cloned();
        let (resize_icon, resize_name) = if maximized {
            (self.icons.restore, "Restore")
        } else {
            (self.icons.maximize, "Maximize")
        };
        [
            TitleBarButton {
                icon: self.icons.minimize,
                name: "Minimize",
                look: ButtonLook::plain(activation),
                action: Box::new(move || send(&minimize, WindowCommand::Minimize(address))),
            },
            TitleBarButton {
                icon: resize_icon,
                name: resize_name,
                look: ButtonLook::plain(activation),
                action: Box::new(move || request_maximized(window.as_ref(), !maximized)),
            },
            TitleBarButton {
                icon: self.icons.close,
                name: "Close",
                look: ButtonLook {
                    hovered: glass::hovered_close_button(BUTTON_DIAMETER),
                    ink: glass::ink(activation),
                },
                action: Box::new(move || send(&close, WindowCommand::Close(address))),
            },
        ]
    }
}

fn is_open(
    windows: &State<FramedWindows>,
    address: WindowAddress,
    pointer: &State<InteractionState>,
) -> bool {
    windows.with(|windows| windows.mode(address)) == Some(FrameMode::Lens)
        && pointer.with(|interaction| interaction.pointer.is_hovered_within())
}

fn opening(windows: &State<FramedWindows>, address: WindowAddress) -> BarOpening {
    (windows.with(|windows| windows.opening(address))).unwrap_or(BarOpening::Upward)
}

fn compose_grip(ui: &mut Ui, activation: WindowActivation) {
    ui.space(Modifier::new().weight(1.0));
    let grip = Modifier::new()
        .size(GRIP_SIZE.width, GRIP_SIZE.height)
        .material(
            glass::grip(activation),
            Corners::all(GRIP_SIZE.height / 2.0),
        );
    ui.space(grip);
    ui.space(Modifier::new().weight(1.0));
}

struct TitleBarButton {
    icon: &'static Icon,
    name: &'static str,
    look: ButtonLook,
    action: Box<dyn FnMut()>,
}

struct ButtonLook {
    hovered: Material,
    ink: Color,
}

impl ButtonLook {
    fn plain(activation: WindowActivation) -> Self {
        Self {
            hovered: glass::button(BUTTON_DIAMETER),
            ink: glass::ink(activation),
        }
    }
}

fn compose_button(ui: &mut Ui, button: TitleBarButton) {
    let TitleBarButton {
        icon,
        name,
        look,
        action,
    } = button;
    let round = Corners::all(BUTTON_DIAMETER / 2.0);
    let ButtonLook { hovered, ink } = look;
    let looks = StateStyles::new(move |state| {
        let material = if state.pointer.is_hovered() {
            hovered.clone()
        } else {
            glass::button(BUTTON_DIAMETER)
        };
        InteractionAppearance::default().material(material, round)
    })
    .motion(glass::opening_motion());
    let control = Modifier::new()
        .padding((BUTTON_DIAMETER - BUTTON_ICON_SIZE) / 2.0)
        .state_styles(looks)
        .accessible_name(name)
        .color(ink);
    let options = IconOptions {
        size: Some(BUTTON_ICON_SIZE),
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
