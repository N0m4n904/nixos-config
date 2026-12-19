// SPDX-License-Identifier: GPL-3.0-only
mod details;
mod devices;
mod join;
mod labels;
mod routes;
#[cfg(test)]
mod tests;
mod wifi_list;

use super::page_stack::{self, Navigation};
use crate::actions::Actions;
use crate::readings::Readings;
use hyprland_shell_data::network::{
    Device, JoinAttempt, JoinOutcome, Medium, Network, WifiNetwork, WifiNetworks,
};
use lavashell::prelude::*;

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

struct PageContext<'a> {
    navigation: &'a Navigation<Page>,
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
        self.navigation.back_action()
    }
}

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    let network = readings.network.get();
    let attempt = readings.network_join.get();
    let pages = page_stack::remembered(ui, || Page::Devices);
    let stack = pages.get();
    let (depth, page) = shown_page(&stack, network.as_ref());
    let navigation = Navigation::new(pages, depth);
    let context = PageContext {
        navigation: &navigation,
        actions,
        attempt: attempt.as_ref(),
    };
    let devices = network.as_ref().map_or(&[][..], |network| &network.devices);
    page_stack::compose_sliding(ui, depth, |ui| match page {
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
    page_stack::shown_page(pages, |page| page.resolve(network)).unwrap_or((0, ShownPage::Devices))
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
