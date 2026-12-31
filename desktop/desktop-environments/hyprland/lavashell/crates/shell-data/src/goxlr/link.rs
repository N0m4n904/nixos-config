// SPDX-License-Identifier: GPL-3.0-only
mod outbox;

use super::messages::{DaemonResponse, DaemonStatus, Request, Response};
use super::{Mixer, MixerCommand, MixerReading};
use async_channel::{Receiver, Sender};
use async_io::{Async, Timer};
use async_tungstenite::tungstenite::Message;
use async_tungstenite::{WebSocketStream, client_async};
use futures_lite::{StreamExt, future};
use json_patch::{Patch, PatchError};
use lavashell_error_chain::message_chain;
use outbox::Outbox;
use serde_json::Value;
use std::convert::Infallible;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

// https://github.com/GoXLR-on-Linux/goxlr-utility/blob/v1.2.4/daemon/src/cli.rs (checked 2026-12-31)
const DAEMON_PORT: u16 = 14564;
const WEBSOCKET_URL: &str = "ws://localhost:14564/api/websocket";
// The daemon tells nobody when it starts to listen, so the shell asks as often as the daemon looks
// for a GoXLR itself.
const CONNECTION_PAUSE: Duration = Duration::from_secs(1);

#[derive(Debug, thiserror::Error)]
enum LinkBroken {
    #[error("the GoXLR daemon cannot be reached")]
    Unreachable(#[source] io::Error),
    #[error("the websocket of the GoXLR daemon failed")]
    Websocket(#[source] Box<async_tungstenite::tungstenite::Error>),
    #[error("the GoXLR daemon closed its websocket")]
    Closed,
    #[error("a request to the GoXLR daemon cannot be written")]
    Request(#[source] serde_json::Error),
    #[error("a message of the GoXLR daemon cannot be read")]
    Response(#[source] serde_json::Error),
    #[error("the status of the GoXLR daemon cannot be read")]
    Status(#[source] serde_json::Error),
}

pub async fn follow(commands: Receiver<MixerCommand>, reports: Sender<MixerReading>) -> Infallible {
    loop {
        match Link::connect().await {
            Ok(mut link) => {
                let Err(broken) = link.run(&commands, &reports).await;
                log::warn!("{}", message_chain(broken));
                report(&reports, MixerReading::Mixer(None));
            }
            Err(failure) => log::debug!("{}", message_chain(failure)),
        }
        let paused_until = Timer::after(CONNECTION_PAUSE).await;
        log::trace!("the GoXLR daemon is looked for again at {paused_until:?}");
    }
}

enum Step {
    Received(Option<Result<Message, async_tungstenite::tungstenite::Error>>),
    Commanded(MixerCommand),
}

struct Link {
    socket: WebSocketStream<Async<TcpStream>>,
    outbox: Outbox,
    status: Option<Value>,
    reported: Option<Mixer>,
}

impl Link {
    async fn connect() -> Result<Self, LinkBroken> {
        let daemon = SocketAddr::from((Ipv4Addr::LOCALHOST, DAEMON_PORT));
        let stream =
            (Async::<TcpStream>::connect(daemon).await).map_err(LinkBroken::Unreachable)?;
        let (socket, response) = client_async(WEBSOCKET_URL, stream).await?;
        log::debug!("the GoXLR daemon answered {}", response.status());
        Ok(Self {
            socket,
            outbox: Outbox::default(),
            status: None,
            reported: None,
        })
    }

    async fn run(
        &mut self,
        commands: &Receiver<MixerCommand>,
        reports: &Sender<MixerReading>,
    ) -> Result<Infallible, LinkBroken> {
        self.outbox.ask_for_status();
        loop {
            if let Some(request) = self.outbox.next_request() {
                self.send(&request).await?;
            }
            let received = async { Step::Received(self.socket.next().await) };
            let commanded = async {
                match commands.recv().await {
                    Ok(command) => Step::Commanded(command),
                    Err(ended) => {
                        log::debug!("nobody controls the GoXLR any more: {ended}");
                        future::pending().await
                    }
                }
            };
            match future::or(received, commanded).await {
                Step::Received(None) => return Err(LinkBroken::Closed),
                Step::Received(Some(message)) => self.take_message(&message?, reports)?,
                Step::Commanded(command) => self.outbox.put(command),
            }
        }
    }

    async fn send(&mut self, request: &Request) -> Result<(), LinkBroken> {
        let text = serde_json::to_string(request).map_err(LinkBroken::Request)?;
        Ok(self.socket.send(Message::text(text)).await?)
    }

    fn take_message(
        &mut self,
        message: &Message,
        reports: &Sender<MixerReading>,
    ) -> Result<(), LinkBroken> {
        let Message::Text(text) = message else {
            return Ok(());
        };
        let response: Response = serde_json::from_str(text).map_err(LinkBroken::Response)?;
        match response.data {
            DaemonResponse::Ok => self.outbox.take_answer(),
            DaemonResponse::Error(refusal) => {
                log::warn!("the GoXLR daemon refused a request: {refusal}");
                self.outbox.take_answer();
                report(reports, MixerReading::ChangeRefused);
            }
            DaemonResponse::Status(status) => {
                self.outbox.take_answer();
                self.status = Some(status);
                self.report_mixer(reports)?;
            }
            DaemonResponse::Patch(patch) => {
                if let Err(failure) = self.apply(&patch) {
                    log::debug!(
                        "a change of the GoXLR daemon does not fit: {}",
                        message_chain(failure)
                    );
                    self.status = None;
                    self.outbox.ask_for_status();
                } else {
                    self.report_mixer(reports)?;
                }
            }
        }
        Ok(())
    }

    fn apply(&mut self, patch: &Patch) -> Result<(), PatchError> {
        (self.status.as_mut()).map_or(Ok(()), |status| json_patch::patch(status, patch))
    }

    fn report_mixer(&mut self, reports: &Sender<MixerReading>) -> Result<(), LinkBroken> {
        let Some(status) = &self.status else {
            return Ok(());
        };
        let status: DaemonStatus =
            serde::Deserialize::deserialize(status).map_err(LinkBroken::Status)?;
        let mixer = status.into_mixer();
        if mixer != self.reported {
            self.reported.clone_from(&mixer);
            report(reports, MixerReading::Mixer(mixer));
        }
        Ok(())
    }
}

fn report(reports: &Sender<MixerReading>, reading: MixerReading) {
    if let Err(refusal) = reports.try_send(reading) {
        log::debug!("nobody reads the GoXLR any more: {refusal}");
    }
}

impl From<async_tungstenite::tungstenite::Error> for LinkBroken {
    fn from(failure: async_tungstenite::tungstenite::Error) -> Self {
        Self::Websocket(Box::new(failure))
    }
}
