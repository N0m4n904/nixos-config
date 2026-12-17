// SPDX-License-Identifier: GPL-3.0-only
use crate::actions::Actions;
use crate::bar::button;
use crate::icons;
use crate::readings::Readings;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::tray::{MenuAction, MenuEntry, Toggle, TrayCommand, TrayItemId, TrayMenu};
use lavashell::prelude::*;
use std::collections::BTreeSet;

mod placement;

pub use placement::MenuPlacement;

const NAMESPACE: &str = "hyprland-shell-menu";
const ROUNDING: Dp = Dp::new(12.0);
const INSET: Dp = Dp::new(6.0);
const MIN_WIDTH: Dp = Dp::new(180.0);
const ROW_HEIGHT: Dp = Dp::new(28.0);
const ROW_PADDING: Dp = Dp::new(10.0);
const NESTING: Dp = Dp::new(14.0);
const MARK_SIZE: Dp = Dp::new(14.0);
const SEPARATOR: Dp = Dp::new(1.0);

pub fn layer(readings: &Readings, actions: &Actions, placement: &MenuPlacement) -> Layer {
    let menu = readings.tray_menu.clone();
    let (shown, grabbed, cleared) = (menu.clone(), menu.clone(), menu.clone());
    let grab = FocusGrab::new(
        move || grabbed.peek_with(Option::is_some),
        move || cleared.set(None),
    );
    let surface = LayerSurface::new(NAMESPACE)
        .background_blur(BackgroundBlur::Backdrops)
        .layout_state(placement.layout())
        .keyboard(true)
        .focus_grab(grab)
        .shown_when(move || shown.with(Option::is_some));
    let actions = actions.clone();
    let expanded = State::new(BTreeSet::new());
    Layer::new(surface, move |ui| {
        if let Some(open) = menu.get() {
            compose(ui, &open, &menu, &expanded, &actions);
        }
    })
}

fn compose(
    ui: &mut Ui,
    open: &TrayMenu,
    menu: &State<Option<TrayMenu>>,
    expanded: &State<BTreeSet<i32>>,
    actions: &Actions,
) {
    let panel = Modifier::new()
        .min_size(MIN_WIDTH, Dp::ZERO)
        .material(
            glass::bar(WindowActivation::Active, ROW_HEIGHT),
            Corners::all(ROUNDING),
        )
        .padding(INSET);
    let chosen = Chosen {
        item: &open.item,
        menu,
        expanded,
        actions,
    };
    ui.column(panel, |ui| {
        compose_entries(ui, &open.entries, Dp::ZERO, &chosen);
    });
}

struct Chosen<'a> {
    item: &'a TrayItemId,
    menu: &'a State<Option<TrayMenu>>,
    expanded: &'a State<BTreeSet<i32>>,
    actions: &'a Actions,
}

fn compose_entries(ui: &mut Ui, entries: &[MenuEntry], nesting: Dp, chosen: &Chosen<'_>) {
    for entry in entries {
        match entry {
            MenuEntry::Separator => {
                let line = Modifier::new()
                    .fill_max_width()
                    .height(SEPARATOR)
                    .background(tint::FAINT);
                ui.space(line);
            }
            MenuEntry::Action(action) => compose_action(ui, action, nesting, chosen),
        }
    }
}

fn compose_action(ui: &mut Ui, action: &MenuAction, nesting: Dp, chosen: &Chosen<'_>) {
    let ink = if action.enabled {
        tint::TEXT
    } else {
        tint::MUTED
    };
    let opens_submenu = !action.children.is_empty();
    let press = press_action(action, chosen);
    let pressable = Modifier::new()
        .fill_max_width()
        .state_styles(button::hover_glass(ROW_HEIGHT))
        .enabled(action.enabled);
    let row = Modifier::new()
        .fill_max_width()
        .height(ROW_HEIGHT)
        .align_items(Align::Center)
        .gap(button::STATUS.icon / 2.0)
        .insets(Insets {
            left: ROW_PADDING + nesting,
            right: ROW_PADDING,
            ..Insets::default()
        });
    ui.button(pressable, press, |ui| {
        ui.row(row, |ui| {
            compose_toggle(ui, action.toggle, ink);
            let label = Modifier::new()
                .weight(1.0)
                .max_lines(1)
                .font_size(type_size::BODY)
                .color(ink);
            ui.text(action.label.clone(), label);
            if opens_submenu {
                compose_mark(ui, icons::submenu(), ink);
            }
        });
    });
    if opens_submenu
        && chosen
            .expanded
            .with(|expanded| expanded.contains(&action.id))
    {
        compose_entries(ui, &action.children, nesting + NESTING, chosen);
    }
}

fn press_action(action: &MenuAction, chosen: &Chosen<'_>) -> Box<dyn FnMut()> {
    let id = action.id;
    if action.children.is_empty() {
        let (item, menu, actions) = (
            chosen.item.clone(),
            chosen.menu.clone(),
            chosen.actions.clone(),
        );
        Box::new(move || {
            actions.tray(TrayCommand::ChooseMenuEntry {
                item: item.clone(),
                entry: id,
            });
            menu.set(None);
        })
    } else {
        let expanded = chosen.expanded.clone();
        Box::new(move || {
            expanded.update(|expanded| *expanded = &*expanded ^ &BTreeSet::from([id]));
        })
    }
}

fn compose_toggle(ui: &mut Ui, toggle: Option<Toggle>, ink: Color) {
    match toggle {
        Some(Toggle::Checkmark { on: true }) => compose_mark(ui, icons::checked(), ink),
        Some(Toggle::Radio { on: true }) => compose_mark(ui, icons::chosen(), ink),
        Some(Toggle::Checkmark { on: false } | Toggle::Radio { on: false }) => {
            ui.space(Modifier::new().size(MARK_SIZE, MARK_SIZE));
        }
        None => {}
    }
}

fn compose_mark(ui: &mut Ui, icon: &'static Icon, ink: Color) {
    let options = IconOptions {
        size: Some(MARK_SIZE),
        ..IconOptions::default()
    };
    ui.icon(icon, options, Modifier::new().color(ink));
}
