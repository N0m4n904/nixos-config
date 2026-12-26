// SPDX-License-Identifier: GPL-3.0-only
use super::{Reading, pictures, send};
use async_channel::Receiver;
use futures_lite::future;
use hyprland_ipc::WindowAddress;
use hyprland_shell_data::window_capture::{PictureBounds, WindowCapture};
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WantedPicture {
    pub window: WindowAddress,
    pub bounds: PictureBounds,
}

pub async fn follow_wanted(
    requests: &Receiver<Vec<WantedPicture>>,
    readings: &MessageSender<Reading>,
) {
    let mut capture = None;
    let mut waiting = VecDeque::new();
    loop {
        let requested = match waiting.pop_front() {
            None => requests.recv().await,
            Some(wanted) => {
                let pictured = async {
                    report_picture(&mut capture, wanted, readings).await;
                    None
                };
                let requested = async { Some(requests.recv().await) };
                let Some(requested) = future::or(requested, pictured).await else {
                    continue;
                };
                waiting.push_front(wanted);
                requested
            }
        };
        let Ok(wanted) = requested else {
            return;
        };
        put_first(wanted, &mut waiting);
    }
}

fn put_first(wanted: Vec<WantedPicture>, waiting: &mut VecDeque<WantedPicture>) {
    waiting.retain(|earlier| wanted.iter().all(|newer| newer.window != earlier.window));
    for picture in wanted.into_iter().rev() {
        waiting.push_front(picture);
    }
}

async fn report_picture(
    connected: &mut Option<WindowCapture>,
    WantedPicture { window, bounds }: WantedPicture,
    readings: &MessageSender<Reading>,
) {
    *connected = connected.take().or_else(connect_capture);
    let Some(capture) = connected else {
        return;
    };
    match capture.capture_window(window, bounds).await {
        Ok(Ok(picture)) => {
            if let Some(picture) = pictures::window_picture(picture) {
                send(readings, Reading::WindowPicture { window, picture });
            }
        }
        Ok(Err(failure)) => log::debug!("{window} has no picture: {}", message_chain(failure)),
        Err(broken) => {
            log::warn!("{}", message_chain(broken));
            *connected = None;
        }
    }
}

fn connect_capture() -> Option<WindowCapture> {
    WindowCapture::connect()
        .inspect_err(|failure| {
            log::warn!("windows cannot be pictured: {}", message_chain(failure));
        })
        .ok()
}

#[cfg(test)]
mod tests;
