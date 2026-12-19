// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, labels};
use crate::actions::Actions;
use crate::icons;
use crate::panels::page_parts::{self as parts, Pill, PillLook};
use crate::panels::page_stack::Navigation;
use hyprland_glass::tint;
use hyprland_shell_data::network::{
    Device, JoinOutcome, JoinRequest, NetworkCommand, Passphrase, WifiNetwork,
};
use lavashell::prelude::*;

const PASSWORD_FIELD: &str = "network-password";
const PASSWORD: &str = "Password";
const ENTER_PASSWORD: &str = "Enter password";
const CONNECT: &str = "Connect";
const CONNECTING: &str = "Connecting…";
const MASK: char = '•';

pub fn open(
    navigation: &Navigation<Page>,
    focus: &FocusRequests,
    interface: &str,
    network: &WifiNetwork,
    retrying: bool,
) {
    navigation.open(Page::Join {
        interface: interface.to_owned(),
        network: network.clone(),
        retrying,
    });
    focus.focus(PASSWORD_FIELD);
}

pub fn compose(
    ui: &mut Ui,
    device: &Device,
    network: &WifiNetwork,
    retrying: bool,
    context: &PageContext<'_>,
) {
    parts::compose_page_header(ui, &network.name, None, context.back());
    compose_summary(ui, network);
    parts::compose_section_label(ui, PASSWORD, |_| {});
    let passphrase = ui.state("passphrase", ProtectedText::new).peek();
    let asked = ui.state("asked-to-join", || retrying);
    let outcome = (context.outcome_for(&device.interface, &network.name)).filter(|_| asked.get());
    let pending = outcome == Some(JoinOutcome::Pending);
    let ready = !pending && long_enough(&passphrase);
    let request = JoinIntent {
        interface: device.interface.clone(),
        network: network.name.clone(),
        passphrase: passphrase.clone(),
        asked,
    };
    let actions = context.actions.clone();
    let join = move || request.send(&actions);
    compose_field(ui, &passphrase, join.clone());
    if let Some(JoinOutcome::Failed(failure)) = outcome {
        parts::compose_error(ui, labels::join_failure(failure));
    }
    compose_connect(ui, ready, pending, join);
}

fn compose_connect(ui: &mut Ui, ready: bool, pending: bool, join: impl FnMut() + 'static) {
    let pill = Pill {
        label: if pending { CONNECTING } else { CONNECT },
        look: if ready {
            PillLook::Lit
        } else {
            PillLook::Plain(tint::MUTED)
        },
        enabled: ready,
    };
    parts::compose_pill_button(ui, &pill, join);
}

fn long_enough(passphrase: &ProtectedText) -> bool {
    Passphrase::long_enough(passphrase.masked(MASK).chars().count())
}

#[derive(Clone)]
struct JoinIntent {
    interface: String,
    network: String,
    passphrase: ProtectedText,
    asked: State<bool>,
}

impl JoinIntent {
    fn send(&self, actions: &Actions) {
        if !long_enough(&self.passphrase) {
            return;
        }
        let typed = self.passphrase.take();
        let Some(passphrase) = typed.expose(|text| Passphrase::new(text.to_owned())) else {
            return;
        };
        self.asked.set(true);
        actions.network(NetworkCommand::Join(JoinRequest {
            interface: self.interface.clone(),
            network: self.network.clone(),
            passphrase: Some(passphrase),
        }));
    }
}

fn compose_summary(ui: &mut Ui, network: &WifiNetwork) {
    let icon = icons::wifi_signal(network.signal);
    let summary = labels::network_signal_summary(network);
    parts::compose_summary(ui, icon, &network.name, &summary);
}

fn compose_field(ui: &mut Ui, passphrase: &ProtectedText, mut join: impl FnMut() + 'static) {
    let submit = move |key| {
        let enter = key == Shortcut::key(Key::Enter);
        if enter {
            join();
        }
        enter
    };
    let field = parts::field_frame()
        .accessible_name(PASSWORD)
        .on_key(submit)
        .tag(PASSWORD_FIELD);
    let options = TextFieldOptions {
        placeholder: ENTER_PASSWORD.to_owned(),
        hints: TextHints::default(),
    };
    ui.protected_input(passphrase.clone(), options, field);
}
