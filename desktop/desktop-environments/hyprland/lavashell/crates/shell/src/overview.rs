// SPDX-License-Identifier: GPL-3.0-only
mod app_grid;
mod backdrop;
mod found;
mod item_look;
mod keys;
mod layout;
mod search_field;
mod selection;
pub mod shown;
mod window_picture;
mod window_results;
mod workspace_preview;

use crate::actions::Actions;
use crate::readings::Readings;
use crate::sources::overview::OverviewOpened;
use crate::window_commands::WindowCommand;
use crate::{bar, dock};
use app_grid::AppGrid;
use found::Found;
use hyprland_glass::{tint, type_size};
use hyprland_shell_data::apps::search::SearchText;
use keys::{Chosen, OverviewKeys, Scrolls};
use lavashell::prelude::*;
use selection::{Section, SectionShape, Selection, Shapes};
use shown::{ShownWallpaper, ShownWindow};
use std::num::{NonZeroU16, NonZeroUsize};
use std::time::Duration;
use window_results::WindowResults;
use workspace_preview::WorkspacePreview;

const NAMESPACE: &str = "hyprland-shell-overview";
const TOP_GAP: Dp = Dp::new(20.0);
const SECTION_GAP: Dp = Dp::new(36.0);
const HEADING_GAP: Dp = Dp::new(12.0);
const SIDE_MARGIN: Dp = Dp::new(24.0);
const MOST_COLUMNS: NonZeroU16 = match NonZeroU16::new(10) {
    Some(most) => most,
    None => NonZeroU16::MIN,
};
const RESULTS_IN_VIEW: usize = 2;
const NOTE_SIZE: Sp = Sp::new(15.0);
const APPS: &str = "Apps";
const WINDOWS: &str = "Windows";
const NO_MATCHES: &str = "No matching apps or windows";
const OPENING: Duration = Duration::from_millis(200);
const CLOSED_SIZE: f64 = 0.96;

pub struct OverviewToggled;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Closed,
    Open,
    Closing,
}

#[derive(Clone)]
pub struct Overview {
    stage: State<Stage>,
    grab: FocusGrab,
}

impl Overview {
    pub fn new() -> Self {
        let stage = State::new(Stage::Closed);
        let (grabbed, cleared) = (stage.clone(), stage.clone());
        let grab = FocusGrab::new(
            move || grabbed.peek() == Stage::Open,
            move || close(&cleared),
        );
        Self { stage, grab }
    }

    pub fn toggle(&self) {
        self.stage.update(|stage| {
            *stage = match stage {
                Stage::Closed | Stage::Closing => Stage::Open,
                Stage::Open => Stage::Closing,
            }
        });
    }

    pub fn close(&self) {
        close(&self.stage);
    }

    pub fn is_open(&self) -> bool {
        self.stage.get() == Stage::Open
    }

    fn is_on_screen(&self) -> bool {
        self.stage.get() != Stage::Closed
    }

    fn finish_closing(&self) {
        if self.stage.peek() == Stage::Closing {
            self.stage.set(Stage::Closed);
        }
    }

    pub fn focus_grab(&self) -> FocusGrab {
        self.grab.clone()
    }
}

fn close(stage: &State<Stage>) {
    if stage.peek() == Stage::Open {
        stage.set(Stage::Closing);
    }
}

#[derive(Clone)]
struct Opener {
    actions: Actions,
    overview: Overview,
}

impl Opener {
    fn open(&self, command: WindowCommand) {
        self.actions.window(command);
        self.overview.close();
    }
}

pub fn layer(
    overview: &Overview,
    readings: &Readings,
    actions: &Actions,
    output: &State<MonitorInfo>,
) -> Layer {
    let (shown, open) = (overview.clone(), overview.clone());
    let surface = LayerSurface::new(NAMESPACE)
        .placement(AxisPlacement::Fill, AxisPlacement::Fill)
        .exclusive_zone(ExclusiveZone::IgnoreOthers)
        .keyboard_when(move || open.is_open())
        .focus_grab(overview.focus_grab())
        .shown_when(move || shown.is_on_screen());
    let (readings, output, opener) = (
        readings.clone(),
        output.clone(),
        Opener {
            actions: actions.clone(),
            overview: overview.clone(),
        },
    );
    Layer::new(surface, move |ui| compose(ui, &readings, &output, &opener))
}

fn compose(ui: &mut Ui, readings: &Readings, output: &State<MonitorInfo>, opener: &Opener) {
    let closing = opener.overview.clone();
    ui.on_shortcut(Shortcut::key(Key::Escape), move || closing.close());
    once_per_opening(ui, output, &opener.actions);
    let motion = OpeningMotion::of(ui, &opener.overview);
    let query = ui.state("query", String::new);
    let chosen = ui.state("chosen", || None::<Chosen>);
    let scrolls = Scrolls {
        apps: ui.state("apps", || ScrollState::new(Axis::Vertical)).peek(),
        windows: (ui.state("windows", || ScrollState::new(Axis::Horizontal))).peek(),
    };
    let (apps, windows) = (
        readings.overview_apps.get(),
        readings.overview_windows.get(),
    );
    let wallpaper = readings.overview_wallpaper.get();
    let typed = query.get();
    let text = SearchText::new(&typed);
    let found = Found::of(&apps, &windows, text.as_ref());
    let monitor = ui.viewport().size;
    let room = Room::of(monitor);
    let shapes = Shapes {
        windows: SectionShape {
            count: found.windows.len(),
            columns: NonZeroUsize::new(found.windows.len()).unwrap_or(NonZeroUsize::MIN),
        },
        apps: SectionShape {
            count: found.apps.len(),
            columns: room.columns,
        },
    };
    let earlier = chosen.get().filter(|chosen| chosen.query == typed);
    let selection = shapes.resolve(earlier.map(|chosen| chosen.selection), text.is_some());
    let keys = OverviewKeys {
        shapes,
        selection,
        selected: selection.and_then(|selection| found.command(selection)),
        query: typed,
        chosen,
        scrolls: scrolls.clone(),
        opener: opener.clone(),
    };
    let closing = opener.overview.clone();
    let screen = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .input_propagation(InputPropagation::Pass(
            InputFilter::default().intercept(move |input| keys.press(input)),
        ))
        .on_activate(move |_| closing.close());
    let content = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .insets(Insets {
            top: bar::ROOM + TOP_GAP,
            bottom: dock::ROOM,
            ..Insets::default()
        })
        .gap(SECTION_GAP)
        .align_items(Align::Center);
    let shown = Shown {
        found: &found,
        selection,
        room,
        scrolls: &scrolls,
        stacked: &windows,
        wallpaper: wallpaper.as_ref(),
        monitor,
    };
    let results = Modifier::new()
        .weight(1.0)
        .fill_max_width()
        .gap(SECTION_GAP)
        .align_items(Align::Center);
    ui.stack(screen, |ui| {
        backdrop::compose(ui, wallpaper.as_ref(), motion.fade.clone());
        ui.column(content.then(motion.fade), |ui| {
            search_field::compose(ui, &query);
            ui.column(results.then(motion.growth), |ui| {
                if text.is_some() {
                    compose_found(ui, &shown, opener);
                } else {
                    compose_everything(ui, &shown, opener);
                }
            });
        });
    });
}

struct OpeningMotion {
    fade: Modifier,
    growth: Modifier,
}

impl OpeningMotion {
    fn of(ui: &mut Ui, overview: &Overview) -> Self {
        let open = overview.is_open();
        let shown = |closed| if open { 1.0 } else { closed };
        let spec = Tween::new(OPENING).easing(Easing::QuartOut);
        let fade = ui.animate_presence("fade", shown(0.0), 0.0, spec);
        let growth = ui.animate_presence("growth", shown(CLOSED_SIZE), CLOSED_SIZE, spec);
        match fade.and_then(|fade| Ok((fade, growth?))) {
            Ok((fade, growth)) => {
                if fade.is_finished() {
                    overview.finish_closing();
                }
                Self {
                    fade: Modifier::new().animated_opacity(fade),
                    growth: Modifier::new().animated_shrink(growth),
                }
            }
            Err(failure) => {
                log::warn!("the overview cannot fade: {failure}");
                overview.finish_closing();
                Self {
                    fade: Modifier::new(),
                    growth: Modifier::new(),
                }
            }
        }
    }
}

fn once_per_opening(ui: &mut Ui, output: &State<MonitorInfo>, actions: &Actions) {
    let (focus, reading) = (ui.focus_requests(), actions.clone());
    let output = output.peek_with(|output| output.name.clone());
    drop(ui.state("opened", move || {
        focus.focus(search_field::FIELD_TAG);
        reading.read_overview(OverviewOpened { output });
    }));
}

#[derive(Clone, Copy)]
struct Room {
    columns: NonZeroUsize,
    grid_width: Dp,
}

impl Room {
    fn of(viewport: Size) -> Self {
        let width = viewport.width - SIDE_MARGIN * 2.0;
        let columns = layout::column_count(width, app_grid::CELL.width, MOST_COLUMNS);
        Self {
            columns,
            grid_width: app_grid::width(columns.get(), columns),
        }
    }
}

struct Shown<'a> {
    found: &'a Found<'a>,
    selection: Option<Selection>,
    room: Room,
    scrolls: &'a Scrolls,
    stacked: &'a [ShownWindow],
    wallpaper: Option<&'a ShownWallpaper>,
    monitor: Size,
}

impl Shown<'_> {
    fn selected_in(&self, section: Section) -> Option<usize> {
        (self.selection)
            .filter(|selection| selection.section == section)
            .map(|selection| selection.index)
    }

    fn app_grid(&self) -> AppGrid<'_> {
        AppGrid {
            apps: &self.found.apps,
            columns: self.room.columns,
            selected: self.selected_in(Section::Apps),
            scroll: &self.scrolls.apps,
        }
    }
}

fn compose_everything(ui: &mut Ui, shown: &Shown<'_>, opener: &Opener) {
    let preview = WorkspacePreview {
        stacked: shown.stacked,
        selected: (shown.selected_in(Section::Windows))
            .and_then(|index| shown.found.windows.get(index))
            .map(|window| window.address),
        monitor: shown.monitor,
        wallpaper: shown
            .wallpaper
            .map(|wallpaper| &wallpaper.workspace_preview),
    };
    workspace_preview::compose(ui, &preview, opener);
    app_grid::compose(ui, &shown.app_grid(), Modifier::new().weight(1.0), opener);
}

fn compose_found(ui: &mut Ui, shown: &Shown<'_>, opener: &Opener) {
    let found = shown.found;
    if found.is_empty() {
        let note = Modifier::new().font_size(NOTE_SIZE).color(tint::SECONDARY);
        ui.text(NO_MATCHES, note);
        return;
    }
    let grid = shown.app_grid();
    let width = (app_grid::width(found.apps.len(), grid.columns))
        .max(window_results::width(RESULTS_IN_VIEW))
        .min(shown.room.grid_width);
    let column = Modifier::new()
        .weight_up_to(1.0)
        .width(width)
        .gap(SECTION_GAP);
    ui.column(column, |ui| {
        if !found.apps.is_empty() {
            compose_section(ui, APPS, Modifier::new().weight_up_to(1.0), |ui| {
                app_grid::compose(ui, &grid, Modifier::new().weight_up_to(1.0), opener);
            });
        }
        if !found.windows.is_empty() {
            compose_section(ui, WINDOWS, Modifier::new(), |ui| {
                let results = WindowResults {
                    windows: &found.windows,
                    selected: shown.selected_in(Section::Windows),
                    scroll: &shown.scrolls.windows,
                };
                window_results::compose(ui, &results, opener);
            });
        }
    });
}

fn compose_section(ui: &mut Ui, heading: &str, frame: Modifier, content: impl FnOnce(&mut Ui)) {
    ui.column(frame.fill_max_width().gap(HEADING_GAP), |ui| {
        let label = Modifier::new()
            .font_size(type_size::BODY)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::SECONDARY);
        ui.text(heading, label);
        content(ui);
    });
}
