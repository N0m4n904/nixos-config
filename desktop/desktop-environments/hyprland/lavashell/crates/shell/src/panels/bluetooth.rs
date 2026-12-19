// SPDX-License-Identifier: GPL-3.0-only
mod adapters;
mod details;
mod device_list;
mod labels;
mod pair;
#[cfg(test)]
mod tests;

use super::page_parts;
use super::page_stack::{self, Navigation};
use crate::actions::Actions;
use crate::readings::Readings;
use hyprland_shell_data::bluetooth::{
    Adapter, AdapterId, Bluetooth, BluetoothCommand, Device, DeviceId, PairingPrompt,
};
use lavashell::prelude::*;

const TITLE: &str = "Bluetooth";
const NO_ADAPTERS: &str = "No Bluetooth adapters found";

#[derive(Clone, Debug, PartialEq)]
enum Page {
    Start,
    Devices { adapter: AdapterId },
    Pair { device: DeviceId },
    Details { device: DeviceId },
}

enum ShownPage<'a> {
    NoAdapters,
    Adapters(&'a [Adapter]),
    Devices { adapter: &'a Adapter, chosen: bool },
    Pair(&'a Device, Option<&'a PairingPrompt>),
    Details(&'a Device),
}

struct PageContext<'a> {
    navigation: &'a Navigation<Page>,
    actions: &'a Actions,
}

impl PageContext<'_> {
    fn back(&self) -> impl FnMut() + 'static {
        self.navigation.back_action()
    }

    fn command(&self, command: BluetoothCommand) -> impl FnMut() + 'static {
        let actions = self.actions.clone();
        move || actions.bluetooth(command.clone())
    }

    fn command_then_back(&self, command: BluetoothCommand) -> impl FnMut() + 'static {
        let (mut send, mut back) = (self.command(command), self.back());
        move || {
            send();
            back();
        }
    }
}

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    let bluetooth = readings.bluetooth.get();
    let pages = page_stack::remembered(ui, || Page::Start);
    let stack = pages.get();
    let (depth, page) = shown_page(&stack, bluetooth.as_ref());
    let navigation = Navigation::new(pages, depth);
    let context = PageContext {
        navigation: &navigation,
        actions,
    };
    page_stack::compose_sliding(ui, depth, |ui| match page {
        ShownPage::NoAdapters => {
            page_parts::compose_title(ui, TITLE);
            page_parts::compose_note(ui, NO_ADAPTERS);
        }
        ShownPage::Adapters(adapters) => adapters::compose(ui, adapters, &context),
        ShownPage::Devices { adapter, chosen } => {
            device_list::compose(ui, adapter, chosen, &context);
        }
        ShownPage::Pair(device, prompt) => pair::compose(ui, device, prompt, &context),
        ShownPage::Details(device) => details::compose(ui, device, &context),
    });
}

fn shown_page<'a>(pages: &'a [Page], bluetooth: Option<&'a Bluetooth>) -> (usize, ShownPage<'a>) {
    page_stack::shown_page(pages, |page| page.resolve(bluetooth))
        .unwrap_or((0, ShownPage::NoAdapters))
}

impl Page {
    fn resolve<'a>(&self, bluetooth: Option<&'a Bluetooth>) -> Option<ShownPage<'a>> {
        let adapters = bluetooth.map_or(&[][..], |bluetooth| &bluetooth.adapters);
        let device = |id: &DeviceId| {
            (adapters.iter().flat_map(|adapter| &adapter.devices)).find(|device| device.id == *id)
        };
        match self {
            Self::Start => Some(match adapters {
                [] => ShownPage::NoAdapters,
                [adapter] => ShownPage::Devices {
                    adapter,
                    chosen: false,
                },
                several => ShownPage::Adapters(several),
            }),
            Self::Devices { adapter } => {
                (adapters.iter())
                    .find(|shown| shown.id == *adapter)
                    .map(|adapter| ShownPage::Devices {
                        adapter,
                        chosen: true,
                    })
            }
            Self::Pair { device: id } => {
                let prompt = (bluetooth.and_then(|bluetooth| bluetooth.prompt.as_ref()))
                    .filter(|prompt| prompt.device == *id);
                device(id)
                    .filter(|device| !device.state.is_connected())
                    .map(|device| ShownPage::Pair(device, prompt))
            }
            Self::Details { device: id } => device(id).map(ShownPage::Details),
        }
    }
}
