// SPDX-License-Identifier: GPL-3.0-only
use super::{LoopStatus, NowPlaying, Playback};
use std::collections::HashMap;
use std::path::PathBuf;
use url::Url;
use zbus::Connection;
use zbus::names::OwnedBusName;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedValue;

// https://specifications.freedesktop.org/mpris-spec/latest/ (checked 2026-12-17)
pub const PLAYER_PATH: &str = "/org/mpris/MediaPlayer2";
const TITLE: &str = "xesam:title";
const ARTISTS: &str = "xesam:artist";
const ART_URL: &str = "mpris:artUrl";

#[zbus::proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_path = "/org/mpris/MediaPlayer2"
)]
pub trait Player {
    fn play_pause(&self) -> zbus::Result<()>;
    fn previous(&self) -> zbus::Result<()>;
    fn next(&self) -> zbus::Result<()>;
    #[zbus(property)]
    fn playback_status(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn metadata(&self) -> zbus::Result<HashMap<String, OwnedValue>>;
    #[zbus(property)]
    fn can_go_previous(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn can_go_next(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn loop_status(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn set_loop_status(&self, status: &str) -> zbus::Result<()>;
    #[zbus(property)]
    fn shuffle(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_shuffle(&self, shuffle: bool) -> zbus::Result<()>;
}

impl PlayerProxy<'static> {
    pub async fn for_player(session: &Connection, name: OwnedBusName) -> zbus::Result<Self> {
        Self::builder(session)
            .destination(name)?
            .cache_properties(CacheProperties::No)
            .build()
            .await
    }
}

pub async fn read(session: &Connection, name: OwnedBusName) -> zbus::Result<NowPlaying> {
    let player = PlayerProxy::for_player(session, name.clone()).await?;
    let metadata = player.metadata().await?;
    Ok(NowPlaying {
        player: name,
        title: text(&metadata, TITLE).unwrap_or_default(),
        artists: texts(&metadata, ARTISTS),
        art: text(&metadata, ART_URL).and_then(|url| local_file(&url)),
        playback: playback(&player.playback_status().await?),
        can_go_previous: player.can_go_previous().await?,
        can_go_next: player.can_go_next().await?,
        loop_status: (player.loop_status().await.ok()).and_then(|status| loop_status(&status)),
        shuffle: player.shuffle().await.ok(),
    })
}

pub const fn loop_status_spelling(status: LoopStatus) -> &'static str {
    match status {
        LoopStatus::None => "None",
        LoopStatus::Track => "Track",
        LoopStatus::Playlist => "Playlist",
    }
}

fn loop_status(spelling: &str) -> Option<LoopStatus> {
    [LoopStatus::None, LoopStatus::Track, LoopStatus::Playlist]
        .into_iter()
        .find(|status| loop_status_spelling(*status) == spelling)
}

fn playback(spelling: &str) -> Playback {
    match spelling {
        "Playing" => Playback::Playing,
        "Paused" => Playback::Paused,
        _ => Playback::Stopped,
    }
}

fn text(metadata: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    String::try_from(metadata.get(key)?.try_clone().ok()?).ok()
}

fn texts(metadata: &HashMap<String, OwnedValue>, key: &str) -> Vec<String> {
    (metadata.get(key))
        .and_then(|value| value.try_clone().ok())
        .and_then(|value| Vec::<String>::try_from(value).ok())
        .unwrap_or_default()
}

pub fn local_file(art_url: &str) -> Option<PathBuf> {
    Url::parse(art_url).ok()?.to_file_path().ok()
}
