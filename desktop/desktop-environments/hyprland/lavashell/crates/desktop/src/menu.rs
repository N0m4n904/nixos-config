// SPDX-License-Identifier: GPL-3.0-only
use async_channel::Sender;
use hyprland_glass::tint;
use hyprland_menu::{self as menu_look, MenuOpening};
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-desktop-menu";
const CHANGE_WALLPAPER: &str = "Change Wallpaper…";

pub struct FileDialogRequested;
pub struct FileDialogClosed;

#[derive(Clone)]
pub struct FileDialog {
    open: State<bool>,
    requests: Sender<FileDialogRequested>,
}

impl FileDialog {
    pub fn new(requests: Sender<FileDialogRequested>) -> Self {
        Self {
            open: State::new(false),
            requests,
        }
    }

    fn open(&self) {
        if self.open.peek() {
            return;
        }
        match self.requests.try_send(FileDialogRequested) {
            Ok(()) => self.open.set(true),
            Err(refusal) => log::error!("no file dialog can be opened: {refusal}"),
        }
    }

    pub fn closed(&self) {
        self.open.set(false);
    }
}

#[derive(Clone)]
pub struct DesktopMenu {
    open: State<bool>,
    layout: State<LayerLayout>,
    output: State<MonitorInfo>,
    grab: FocusGrab,
}

impl DesktopMenu {
    pub fn new(output: &State<MonitorInfo>) -> Self {
        let open = State::new(false);
        let (grabbed, cleared) = (open.clone(), open.clone());
        let corner = AxisPlacement::Start(Extent::Content);
        Self {
            open,
            layout: State::new(menu_layout(corner, corner, LayerMargins::default())),
            output: output.clone(),
            grab: FocusGrab::new(move || grabbed.peek(), move || cleared.set(false)),
        }
    }

    pub fn open_at(&self, point: Point) {
        let monitor = self.output.peek_with(|output| output.size);
        match layout_at(point, monitor) {
            Ok(layout) => {
                self.layout.set(layout);
                self.open.set(true);
            }
            Err(refusal) => log::warn!("the desktop menu cannot open at {point:?}: {refusal}"),
        }
    }

    pub fn close(&self) {
        self.open.set(false);
    }

    pub fn focus_grab(&self) -> FocusGrab {
        self.grab.clone()
    }
}

pub fn layer(menu: &DesktopMenu, dialog: &FileDialog) -> Layer {
    let shown = menu.open.clone();
    let surface = LayerSurface::new(NAMESPACE)
        .background_blur(BackgroundBlur::Backdrops)
        .layout_state(menu.layout.clone())
        .keyboard(true)
        .focus_grab(menu.focus_grab())
        .shown_when(move || shown.get());
    let (menu, dialog) = (menu.clone(), dialog.clone());
    Layer::new(surface, move |ui| compose(ui, &menu, &dialog))
}

fn compose(ui: &mut Ui, menu: &DesktopMenu, dialog: &FileDialog) {
    let closing = menu.clone();
    ui.on_shortcut(Shortcut::key(Key::Escape), move || closing.close());
    ui.column(menu_look::panel(), |ui| {
        let (menu, dialog) = (menu.clone(), dialog.clone());
        let choose = move || {
            menu.close();
            dialog.open();
        };
        ui.button(menu_look::pressable_row(), choose, |ui| {
            ui.row(menu_look::row_content(Dp::ZERO), |ui| {
                ui.text(CHANGE_WALLPAPER, menu_look::label(tint::TEXT));
            });
        });
    });
}

fn layout_at(point: Point, monitor: Size) -> Result<LayerLayout, NumberError> {
    let horizontal = MenuOpening::toward_room(point.x, monitor.width);
    let vertical = MenuOpening::toward_room(point.y, monitor.height);
    let margins = LayerMargins {
        top: vertical.start_margin()?,
        bottom: vertical.end_margin()?,
        left: horizontal.start_margin()?,
        right: horizontal.end_margin()?,
    };
    Ok(menu_layout(
        horizontal.placement(),
        vertical.placement(),
        margins,
    ))
}

fn menu_layout(
    horizontal: AxisPlacement,
    vertical: AxisPlacement,
    margins: LayerMargins,
) -> LayerLayout {
    LayerLayout {
        margins,
        horizontal,
        vertical,
        exclusive_zone: ExclusiveZone::IgnoreOthers,
    }
}
