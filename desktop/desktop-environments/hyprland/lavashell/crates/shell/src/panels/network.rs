// SPDX-License-Identifier: GPL-3.0-only
mod details;
mod devices;
mod join;
mod labels;
mod parts;
mod routes;
#[cfg(test)]
mod tests;
mod wifi_list;

use crate::actions::Actions;
use crate::readings::Readings;
use hyprland_glass as glass;
use hyprland_shell_data::network::{
    Device, JoinAttempt, JoinOutcome, Medium, Network, WifiNetwork, WifiNetworks,
};
use lavashell::prelude::*;
use std::cmp::Ordering;
use std::fmt::Display;

const PAGE_GAP: Dp = Dp::new(6.0);
const SLIDE_DISTANCE: Dp = Dp::new(296.0);

#[derive(Clone, Debug, PartialEq)]
enum Page {
    Devices,
    WifiList {
        interface: String,
    },
    Join {
        interface: String,
        network: WifiNetwork,
        retrying: bool,
    },
    Details {
        interface: String,
    },
    Routes {
        interface: String,
    },
}

enum ShownPage<'a> {
    Devices,
    WifiList(&'a Device, &'a WifiNetworks),
    Join(&'a Device, &'a WifiNetwork, bool),
    Details(&'a Device),
    Routes(&'a Device),
}

#[derive(Clone)]
struct Navigation {
    pages: State<Vec<Page>>,
    shown: usize,
}

impl Navigation {
    fn open(&self, page: Page) {
        let shown = self.shown;
        self.pages.update(|pages| {
            pages.truncate(shown + 1);
            pages.push(page);
        });
    }

    fn back(&self) {
        let shown = self.shown;
        self.pages.update(|pages| pages.truncate(shown.max(1)));
    }
}

struct PageContext<'a> {
    navigation: &'a Navigation,
    actions: &'a Actions,
    attempt: Option<&'a JoinAttempt>,
}

impl PageContext<'_> {
    fn outcome_for(&self, interface: &str, network: &str) -> Option<JoinOutcome> {
        (self.attempt)
            .filter(|attempt| attempt.interface == interface && attempt.network == network)
            .map(|attempt| attempt.outcome)
    }

    fn back(&self) -> impl FnMut() + 'static {
        let navigation = self.navigation.clone();
        move || navigation.back()
    }
}

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    let network = readings.network.get();
    let attempt = readings.network_join.get();
    let pages = ui.state("network-pages", || vec![Page::Devices]);
    let stack = pages.get();
    let (depth, page) = shown_page(&stack, network.as_ref());
    let navigation = Navigation {
        pages,
        shown: depth,
    };
    let context = PageContext {
        navigation: &navigation,
        actions,
        attempt: attempt.as_ref(),
    };
    let devices = network.as_ref().map_or(&[][..], |network| &network.devices);
    compose_sliding(ui, depth, |ui| match page {
        ShownPage::Devices => devices::compose(ui, devices, &context),
        ShownPage::WifiList(device, networks) => wifi_list::compose(ui, device, networks, &context),
        ShownPage::Join(device, wanted, retrying) => {
            join::compose(ui, device, wanted, retrying, &context);
        }
        ShownPage::Details(device) => details::compose(ui, device, &context),
        ShownPage::Routes(device) => routes::compose(ui, device, &context),
    });
}

fn shown_page<'a>(pages: &'a [Page], network: Option<&'a Network>) -> (usize, ShownPage<'a>) {
    (pages.iter().enumerate().rev())
        .find_map(|(depth, page)| page.resolve(network).map(|shown| (depth, shown)))
        .unwrap_or((0, ShownPage::Devices))
}

impl Page {
    fn resolve<'a>(&'a self, network: Option<&'a Network>) -> Option<ShownPage<'a>> {
        let device = |interface: &str| {
            (network?.devices.iter()).find(|device| device.interface == interface)
        };
        let wifi = |interface: &str| {
            let device = device(interface)?;
            match &device.medium {
                Medium::Wifi(networks) => Some((device, networks)),
                Medium::Cable => None,
            }
        };
        match self {
            Self::Devices => Some(ShownPage::Devices),
            Self::WifiList { interface } => {
                wifi(interface).map(|(device, networks)| ShownPage::WifiList(device, networks))
            }
            Self::Join {
                interface,
                network,
                retrying,
            } => {
                let (device, networks) = wifi(interface)?;
                let joined = networks.joined.as_ref().map(|joined| &joined.name);
                (joined != Some(&network.name))
                    .then_some(ShownPage::Join(device, network, *retrying))
            }
            Self::Details { interface } => device(interface).map(ShownPage::Details),
            Self::Routes { interface } => device(interface).map(ShownPage::Routes),
        }
    }
}

fn compose_sliding(ui: &mut Ui, depth: usize, page: impl FnOnce(&mut Ui)) {
    let shown_depth = ui.state("network-shown-depth", || depth);
    let entering_from = match depth.cmp(&shown_depth.peek()) {
        Ordering::Greater => SLIDE_DISTANCE,
        Ordering::Less => -SLIDE_DISTANCE,
        Ordering::Equal => Dp::ZERO,
    };
    shown_depth.set_if_changed(depth);
    let viewport = Modifier::new()
        .fill_max_width()
        .clip(Corners::all(Dp::ZERO));
    ui.column(viewport, |ui| {
        ui.key(depth, Modifier::new().fill_max_width(), |ui| {
            let slide = slide_in(ui, entering_from);
            let sliding = slide.map_or_else(Modifier::new, |slide| {
                Modifier::new().animated_offset(slide)
            });
            ui.column(sliding.fill_max_width().gap(PAGE_GAP), page);
        });
    });
}

fn slide_in(ui: &mut Ui, from: Dp) -> Option<Animation<Point>> {
    started_once(ui, Point::new(from, Dp::ZERO), |slide| {
        slide.animate_to(Point::new(Dp::ZERO, Dp::ZERO), glass::opening_motion())
    })
}

fn started_once<T: Animatable, E: Display>(
    ui: &mut Ui,
    from: T,
    start: impl FnOnce(&Animation<T>) -> Result<(), E>,
) -> Option<Animation<T>> {
    let remembered = ui.state("started-animation", || None::<Animation<T>>);
    if let Some(animation) = remembered.peek() {
        return Some(animation);
    }
    let animation = (ui.motion().animation(from))
        .inspect_err(|failure| log::warn!("a network panel animation cannot be made: {failure}"))
        .ok()?;
    if let Err(failure) = start(&animation) {
        log::warn!("a network panel animation cannot start: {failure}");
    }
    remembered.set(Some(animation.clone()));
    Some(animation)
}
