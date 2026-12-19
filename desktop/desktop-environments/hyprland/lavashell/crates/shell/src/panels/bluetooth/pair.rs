// SPDX-License-Identifier: GPL-3.0-only
use super::{PageContext, labels};
use crate::icons;
use crate::panels::page_parts::{self as parts, Fact, Pill, PillLook, caption};
use hyprland_glass::tint;
use hyprland_shell_data::bluetooth::{
    BluetoothCommand, Device, DeviceState, PairingPrompt, PromptKind,
};
use lavashell::prelude::*;

const PAIR: &str = "Pair";
const RETRY: &str = "Retry";
const PAIRING: &str = "Pairing…";
const CHECK_DEVICE: &str = "Check your device for a pairing confirmation.";
const CANCEL_PAIRING: &str = "Cancel Pairing";
const CONNECTING: &str = "Connecting…";
const CONFIRM: &str = "Confirm";
const CANCEL: &str = "Cancel";

pub fn compose(
    ui: &mut Ui,
    device: &Device,
    prompt: Option<&PairingPrompt>,
    context: &PageContext<'_>,
) {
    parts::compose_page_header(ui, &device.name, None, back(device, context));
    parts::compose_summary(
        ui,
        icons::bluetooth_device(device.kind),
        &device.name,
        &device.address,
    );
    match prompt {
        Some(prompt) => compose_prompt(ui, device, prompt, context),
        None => compose_pairing(ui, device, context),
    }
}

fn back(device: &Device, context: &PageContext<'_>) -> Box<dyn FnMut()> {
    if device.state == DeviceState::Pairing {
        Box::new(context.command_then_back(BluetoothCommand::CancelPair {
            device: device.id.clone(),
        }))
    } else {
        Box::new(context.back())
    }
}

fn compose_pairing(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let facts: Vec<Fact> = [
        Some(("Address", device.address.clone())),
        device.icon.clone().map(|icon| ("Type", icon)),
    ]
    .into_iter()
    .flatten()
    .map(|(label, value)| Fact {
        label,
        value,
        ink: tint::TEXT,
    })
    .collect();
    parts::compose_facts(ui, &facts, &[]);
    let id = device.id.clone();
    match device.state {
        DeviceState::Pairing => {
            parts::compose_centered(ui, PAIRING, caption(tint::SECONDARY));
            parts::compose_centered(ui, CHECK_DEVICE, caption(tint::MUTED));
            compose_cancel_pairing(ui, device, context);
        }
        DeviceState::Connecting => {
            let pill = Pill {
                label: CONNECTING,
                look: PillLook::Plain(tint::MUTED),
                enabled: false,
            };
            parts::compose_pill_button(ui, &pill, || {});
        }
        DeviceState::Connected
        | DeviceState::Disconnecting
        | DeviceState::Paired
        | DeviceState::Available => {
            if let Some(failure) = device.failure {
                parts::compose_error(ui, labels::failure(failure));
            }
            let pill = Pill {
                label: if device.failure.is_some() {
                    RETRY
                } else {
                    PAIR
                },
                look: PillLook::Lit,
                enabled: true,
            };
            let pair = context.command(BluetoothCommand::Pair { device: id });
            parts::compose_pill_button(ui, &pill, pair);
        }
    }
}

fn compose_prompt(ui: &mut Ui, device: &Device, prompt: &PairingPrompt, context: &PageContext<'_>) {
    let explanation = match prompt.kind {
        PromptKind::Compare => labels::compare_question(&device.name),
        PromptKind::Type => labels::type_instruction(&device.name),
    };
    parts::compose_section_label(ui, &explanation, |_| {});
    parts::compose_centered(ui, &labels::code(prompt.code), parts::code_text());
    match prompt.kind {
        PromptKind::Compare => {
            let answer = |confirmed| BluetoothCommand::ConfirmCode {
                device: device.id.clone(),
                confirmed,
            };
            let confirm = Pill {
                label: CONFIRM,
                look: PillLook::Lit,
                enabled: true,
            };
            parts::compose_pill_button(ui, &confirm, context.command(answer(true)));
            let cancel = Pill {
                label: CANCEL,
                look: PillLook::Plain(tint::TEXT),
                enabled: true,
            };
            parts::compose_pill_button(ui, &cancel, context.command(answer(false)));
        }
        PromptKind::Type => compose_cancel_pairing(ui, device, context),
    }
}

fn compose_cancel_pairing(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let pill = Pill {
        label: CANCEL_PAIRING,
        look: PillLook::Plain(tint::ERROR),
        enabled: true,
    };
    let cancel = context.command(BluetoothCommand::CancelPair {
        device: device.id.clone(),
    });
    parts::compose_pill_button(ui, &pill, cancel);
}
