// SPDX-License-Identifier: GPL-3.0-only
use super::{Reading, send};
use crate::volume_popup::PopupChange;
use async_channel::Receiver;
use async_io::Timer;
use futures_lite::{StreamExt, future};
use hyprland_shell_data::audio::{AudioCommand, DefaultOutput};
use hyprland_shell_data::volume::{self, VolumeCommand, VolumeReading};
use lavashell::prelude::MessageSender;
use std::sync::mpsc;
use std::time::Duration;

const POPUP_STAYS: Duration = Duration::from_millis(1500);

pub struct VolumeInputs {
    pub commands: Receiver<VolumeCommand>,
    pub default_outputs: Receiver<Option<DefaultOutput>>,
    pub audio: mpsc::Sender<AudioCommand>,
}

pub fn follow_volume(
    inputs: VolumeInputs,
    readings: &MessageSender<Reading>,
    popup: &MessageSender<PopupChange>,
) {
    let (wanted, popups_wanted) = async_channel::unbounded();
    let VolumeInputs {
        commands,
        default_outputs,
        audio,
    } = inputs;
    let following = volume::follow(commands, default_outputs, &audio, |reading| match reading {
        VolumeReading::Volume(volume) => send(readings, Reading::Volume(volume)),
        VolumeReading::PopupWanted => {
            send(popup, PopupChange::Open);
            if let Err(refusal) = wanted.try_send(()) {
                log::error!("the volume popup would stay open: {refusal}");
            }
        }
    });
    async_io::block_on(future::or(following, close_in_time(popups_wanted, popup)));
}

async fn close_in_time(popups_wanted: Receiver<()>, popup: &MessageSender<PopupChange>) {
    while popups_wanted.recv().await.is_ok() {
        while is_wanted_again(&popups_wanted).await {}
        send(popup, PopupChange::Close);
    }
}

async fn is_wanted_again(popups_wanted: &Receiver<()>) -> bool {
    let wanted = async { popups_wanted.recv().await.ok() };
    let time_up = async { Timer::after(POPUP_STAYS).next().await.and(None) };
    future::or(wanted, time_up).await.is_some()
}
