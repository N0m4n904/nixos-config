// SPDX-License-Identifier: GPL-3.0-only
use super::parts::{self, caption};
use super::{Navigation, Page, PageContext, labels};
use crate::actions::Actions;
use crate::icons;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::network::{
    Device, JoinOutcome, JoinRequest, NetworkCommand, Passphrase, WifiNetwork,
};
use lavashell::prelude::*;

const PASSWORD_FIELD: &str = "network-password";
const PASSWORD: &str = "Password";
const ENTER_PASSWORD: &str = "Enter password";
const CONNECT: &str = "Connect";
const CONNECTING: &str = "Connecting…";
const SUMMARY_ICON_DIAMETER: Dp = Dp::new(28.0);
const FIELD_HEIGHT: Dp = Dp::new(36.0);
const BUTTON_HEIGHT: Dp = Dp::new(38.0);
const FIELD_PADDING: Dp = Dp::new(14.0);
const INSET: Dp = Dp::new(4.0);
const MASK: char = '•';

pub fn open(
    navigation: &Navigation,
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
        parts::compose_failure(ui, failure);
    }
    compose_connect(ui, ready, pending, join);
}

fn compose_connect(ui: &mut Ui, ready: bool, pending: bool, join: impl FnMut() + 'static) {
    let (material, ink) = if ready {
        (glass::lit(BUTTON_HEIGHT), tint::ON_LIT)
    } else {
        (glass::button(BUTTON_HEIGHT), tint::MUTED)
    };
    let button = Modifier::new()
        .fill_max_width()
        .height(BUTTON_HEIGHT)
        .material(material, Corners::all(BUTTON_HEIGHT / 2.0))
        .accessible_name(CONNECT)
        .enabled(ready);
    ui.button(button, join, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .fill_max_height()
            .align_items(Align::Center);
        ui.row(line, |ui| {
            ui.space(Modifier::new());
            let text = Modifier::new()
                .font_size(type_size::BODY)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(ink);
            ui.text(if pending { CONNECTING } else { CONNECT }, text);
            ui.space(Modifier::new());
        });
    });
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
    let line = Modifier::new()
        .fill_max_width()
        .padding_xy(INSET, Dp::new(2.0))
        .gap(Dp::new(8.0))
        .align_items(Align::Center);
    ui.row(line, |ui| {
        let icon = icons::wifi_signal(network.signal);
        parts::compose_round_icon(ui, icon, true, SUMMARY_ICON_DIAMETER);
        ui.column(Modifier::new().weight(1.0), |ui| {
            let name = Modifier::new()
                .max_lines(1)
                .font_size(type_size::BODY)
                .font_weight(FontWeight::MEDIUM)
                .color(tint::TEXT);
            ui.text(network.name.clone(), name);
            let summary = labels::network_signal_summary(network);
            ui.text(summary, caption(tint::SECONDARY).max_lines(1));
        });
    });
}

fn compose_field(ui: &mut Ui, passphrase: &ProtectedText, mut join: impl FnMut() + 'static) {
    let submit = move |key| {
        let enter = key == Shortcut::key(Key::Enter);
        if enter {
            join();
        }
        enter
    };
    let field = Modifier::new()
        .fill_max_width()
        .height(FIELD_HEIGHT)
        .material(glass::field(), Corners::all(FIELD_HEIGHT / 2.0))
        .padding_xy(FIELD_PADDING, Dp::ZERO)
        .font_size(type_size::BODY)
        .color(tint::TEXT)
        .accessible_name(PASSWORD)
        .on_key(submit)
        .tag(PASSWORD_FIELD);
    let options = TextFieldOptions {
        placeholder: ENTER_PASSWORD.to_owned(),
        hints: TextHints::default(),
    };
    ui.protected_input(passphrase.clone(), options, field);
}
