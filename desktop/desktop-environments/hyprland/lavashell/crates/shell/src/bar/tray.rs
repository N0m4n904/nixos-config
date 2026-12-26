// SPDX-License-Identifier: GPL-3.0-only
use super::button::STATUS;
use crate::actions::Actions;
use crate::sources::ShownTrayItem;
use crate::tray_menu::MenuPlacement;
use hyprland_glass as glass;
use hyprland_shell_data::tray::{TrayCommand, TrayItemId};
use lavashell::prelude::*;

const ICON_SIZE: Dp = Dp::new(16.0);

pub fn compose(
    ui: &mut Ui,
    items: &State<Vec<ShownTrayItem>>,
    actions: &Actions,
    placement: &MenuPlacement,
) {
    let items = items.get();
    if items.is_empty() {
        return;
    }
    ui.row(Modifier::new().align_items(Align::Center), |ui| {
        for ShownTrayItem { item, icon } in items {
            compose_item(ui, item.id, item.title, icon, actions, placement);
        }
    });
}

fn compose_item(
    ui: &mut Ui,
    id: TrayItemId,
    title: String,
    icon: Option<Image>,
    actions: &Actions,
    placement: &MenuPlacement,
) {
    let (activating, opening) = (actions.clone(), actions.clone());
    let (activated_at, opened_at) = (placement.clone(), placement.clone());
    let opened = id.clone();
    let slot = Modifier::new()
        .size(STATUS.diameter, STATUS.diameter)
        .padding((STATUS.diameter - ICON_SIZE) / 2.0)
        .state_styles(glass::hover_button(STATUS.diameter))
        .accessible_name(title)
        .on_context(move |request| {
            opened_at.place_under(request.position.x);
            opening.tray(TrayCommand::ShowMenu(opened.clone()));
        })
        .on_activate(move |activation| {
            if let Some(position) = activation.position {
                activated_at.place_under(position.x);
            }
            activating.tray(TrayCommand::Activate(id.clone()));
        });
    ui.stack(slot, |ui| {
        if let Some(icon) = icon {
            let size = Size::new(ICON_SIZE, ICON_SIZE);
            ui.image(
                icon,
                size,
                ImageFit::Contain(ImagePlacement::default()),
                Modifier::new(),
            );
        }
    });
}
