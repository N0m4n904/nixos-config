// SPDX-License-Identifier: GPL-3.0-only
use crate::menu::DesktopMenu;
use hyprland_wallpaper::BASE;
use lavashell::prelude::*;
use std::collections::HashMap;
use std::time::Duration;

const NAMESPACE: &str = "hyprland-desktop";
// Product choice: a new wallpaper takes this long to appear over the earlier one.
const FADE: Duration = Duration::from_millis(600);

pub type PicturesByOutput = HashMap<String, Image>;

#[derive(Clone)]
pub struct Pictures(State<PicturesByOutput>);

impl Pictures {
    pub fn new() -> Self {
        Self(State::new(HashMap::new()))
    }

    pub fn show(&self, pictures: PicturesByOutput) {
        self.0.set(pictures);
    }

    fn on(&self, output: &str) -> Option<Image> {
        self.0.with(|pictures| pictures.get(output).cloned())
    }
}

pub fn layer(pictures: &Pictures, output: State<MonitorInfo>, menu: &DesktopMenu) -> Layer {
    let surface = LayerSurface::new(NAMESPACE)
        .level(LayerLevel::Background)
        .placement(AxisPlacement::Fill, AxisPlacement::Fill)
        .exclusive_zone(ExclusiveZone::IgnoreOthers)
        .admitted_to_focus_grab(menu.focus_grab());
    let (pictures, menu) = (pictures.clone(), menu.clone());
    Layer::new(surface, move |ui| {
        let picture = output
            .with(|output| output.name.clone())
            .and_then(|output| pictures.on(&output));
        compose(ui, picture, &menu);
    })
}

fn compose(ui: &mut Ui, picture: Option<Image>, menu: &DesktopMenu) {
    let stacked = ui.state("stacked", Vec::new);
    if let Some(picture) = picture
        && stacked.with(|stacked| stacked.last() != Some(&picture))
    {
        stacked.update(|stacked| stacked.push(picture));
    }
    let (opening, closing) = (menu.clone(), menu.clone());
    let desktop = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .background(BASE)
        .on_context(move |request| opening.open_at(request.position))
        .on_activate(move |_| closing.close());
    let mut top_covers = false;
    ui.stack(desktop, |ui| {
        for picture in stacked.get() {
            ui.key(picture.id(), Modifier::new(), |ui| {
                top_covers = compose_picture(ui, picture);
            });
        }
    });
    if top_covers && stacked.with(|stacked| stacked.len() > 1) {
        stacked.update(|stacked| drop(stacked.drain(..stacked.len() - 1)));
    }
}

fn compose_picture(ui: &mut Ui, picture: Image) -> bool {
    let size = ui.viewport().size;
    let fade = ui.animate_presence("fade", 1.0, 0.0, Tween::new(FADE).easing(Easing::Smoother));
    let (look, covers) = match fade {
        Ok(fade) => {
            let covers = fade.is_finished();
            (Modifier::new().animated_opacity(fade), covers)
        }
        Err(failure) => {
            log::warn!("the wallpaper cannot fade in: {failure}");
            (Modifier::new(), true)
        }
    };
    ui.image(picture, size, ImageFit::cover(), look);
    covers
}
