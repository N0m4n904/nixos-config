// SPDX-License-Identifier: GPL-3.0-only
use super::player::local_file;
use super::{LoopStatus, NowPlaying, Playback, pick};
use std::path::PathBuf;
use zbus::names::{BusName, OwnedBusName, WellKnownName};

fn player(name: &'static str, playback: Playback) -> NowPlaying {
    NowPlaying {
        player: OwnedBusName::from(BusName::from(WellKnownName::from_static_str_unchecked(
            name,
        ))),
        title: "Instant Crush".to_owned(),
        artists: vec!["Daft Punk".to_owned(), "Julian Casablancas".to_owned()],
        art: None,
        playback,
        can_go_previous: true,
        can_go_next: true,
        loop_status: Some(LoopStatus::None),
        shuffle: Some(false),
    }
}

#[test]
fn a_playing_player_outranks_one_that_was_found_first() {
    let players = vec![
        player(
            "org.mpris.MediaPlayer2.firefox.instance_1_54",
            Playback::Paused,
        ),
        player("org.mpris.MediaPlayer2.spotify", Playback::Playing),
    ];
    assert_eq!(
        pick(players).map(|now| now.playback),
        Some(Playback::Playing)
    );
}

#[test]
fn without_anything_playing_the_first_player_shows() {
    let players = vec![
        player(
            "org.mpris.MediaPlayer2.firefox.instance_1_54",
            Playback::Paused,
        ),
        player("org.mpris.MediaPlayer2.spotify", Playback::Stopped),
    ];
    assert_eq!(
        pick(players).map(|now| now.playback),
        Some(Playback::Paused)
    );
}

#[test]
fn no_player_shows_nothing() {
    assert_eq!(pick(Vec::new()), None);
}

#[test]
fn looping_cycles_from_off_through_the_playlist_to_the_track() {
    assert_eq!(LoopStatus::None.cycled(), LoopStatus::Playlist);
    assert_eq!(LoopStatus::Playlist.cycled(), LoopStatus::Track);
    assert_eq!(LoopStatus::Track.cycled(), LoopStatus::None);
}

#[test]
fn cover_art_is_read_from_local_files_only() {
    assert_eq!(
        local_file("file:///home/noah/.mozilla/firefox-mpris/firefox_54%201.png"),
        Some(PathBuf::from(
            "/home/noah/.mozilla/firefox-mpris/firefox_54 1.png"
        ))
    );
    assert_eq!(local_file("https://i.scdn.co/image/ab67616d0000b273"), None);
}
