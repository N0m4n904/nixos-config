// SPDX-License-Identifier: GPL-3.0-only
mod player;
#[cfg(test)]
mod tests;

use crate::bus::{self, Changes, PROPERTIES, PROPERTIES_CHANGED, SignalRule};
use futures_lite::Stream;
use player::{PLAYER_PATH, PlayerProxy};
use std::path::PathBuf;
use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::names::OwnedBusName;

// https://specifications.freedesktop.org/mpris-spec/latest/#Bus-Name-Policy (checked 2026-12-17)
const PLAYER_NAMESPACE: &str = "org.mpris.MediaPlayer2";
const BUS: &str = "org.freedesktop.DBus";

#[derive(Clone, Debug, PartialEq)]
pub struct NowPlaying {
    pub player: OwnedBusName,
    pub title: String,
    pub artists: Vec<String>,
    pub art: Option<PathBuf>,
    pub playback: Playback,
    pub can_go_previous: bool,
    pub can_go_next: bool,
    pub loop_status: Option<LoopStatus>,
    pub shuffle: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playback {
    Playing,
    Paused,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopStatus {
    None,
    Track,
    Playlist,
}

impl LoopStatus {
    #[must_use]
    pub const fn cycled(self) -> Self {
        match self {
            Self::None => Self::Playlist,
            Self::Playlist => Self::Track,
            Self::Track => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaCommand {
    TogglePlaying,
    Previous,
    Next,
    CycleLoop,
    ToggleShuffle,
}

pub async fn follow(
    session: &Connection,
    commands: impl Stream<Item = MediaCommand>,
    report: impl Fn(Option<NowPlaying>),
) {
    let rules = [
        SignalRule::new(BUS, "NameOwnerChanged")
            .sent_by(BUS)
            .naming(PLAYER_NAMESPACE),
        SignalRule::new(PROPERTIES, PROPERTIES_CHANGED).at(PLAYER_PATH),
    ];
    let (bus, changes) = match players_bus(session, &rules).await {
        Ok(watched) => watched,
        Err(failure) => {
            log::warn!("media players cannot be followed: {failure}");
            report(None);
            return;
        }
    };
    let read = async || now_playing(session, &bus).await;
    let obey = async |playing: &Option<NowPlaying>, command| {
        if let Some(playing) = playing {
            obey(session, playing, command).await;
        }
    };
    bus::serve(changes, commands, read, obey, report).await;
}

async fn players_bus(
    session: &Connection,
    rules: &[SignalRule],
) -> zbus::Result<(DBusProxy<'static>, Changes)> {
    let changes = bus::changes(session, rules).await?;
    Ok((DBusProxy::new(session).await?, changes))
}

async fn now_playing(session: &Connection, bus: &DBusProxy<'_>) -> Option<NowPlaying> {
    let names = bus.list_names().await.ok()?;
    let mut players: Vec<OwnedBusName> = (names.into_iter())
        .filter(|name| name.as_str().starts_with(&format!("{PLAYER_NAMESPACE}.")))
        .collect();
    players.sort();
    let mut playing = Vec::new();
    for name in players {
        match player::read(session, name.clone()).await {
            Ok(state) => playing.push(state),
            Err(failure) => log::debug!("the player {name} cannot be read: {failure}"),
        }
    }
    pick(playing)
}

fn pick(players: Vec<NowPlaying>) -> Option<NowPlaying> {
    let playing = players
        .iter()
        .position(|player| player.playback == Playback::Playing);
    players.into_iter().nth(playing.unwrap_or(0))
}

async fn obey(session: &Connection, playing: &NowPlaying, command: MediaCommand) {
    let result = async {
        let player = PlayerProxy::for_player(session, playing.player.clone()).await?;
        match command {
            MediaCommand::TogglePlaying => player.play_pause().await,
            MediaCommand::Previous => player.previous().await,
            MediaCommand::Next => player.next().await,
            MediaCommand::CycleLoop => match playing.loop_status {
                Some(status) => {
                    player
                        .set_loop_status(player::loop_status_spelling(status.cycled()))
                        .await
                }
                None => Ok(()),
            },
            MediaCommand::ToggleShuffle => match playing.shuffle {
                Some(shuffle) => player.set_shuffle(!shuffle).await,
                None => Ok(()),
            },
        }
    };
    if let Err(failure) = result.await {
        log::warn!("{} refused {command:?}: {failure}", playing.player);
    }
}
