// SPDX-License-Identifier: GPL-3.0-only
use super::{binary_size, celsius, clock, date, gigahertz, link_speed, now_playing, rate};
use hyprland_shell_data::media::{NowPlaying, Playback};
use hyprland_shell_data::quantity::{BitsPerSecond, BytesPerSecond, Celsius, Gigahertz};
use jiff::ZonedDateTime;
use std::time::Duration;
use zbus::names::{BusName, OwnedBusName, WellKnownName};

fn per_second(bytes: u64) -> Option<BytesPerSecond> {
    BytesPerSecond::over(bytes, Duration::from_secs(1))
}

#[test]
fn rates_below_a_megabyte_read_in_kilobytes() {
    assert_eq!(per_second(180_049).map(rate), Some("180.0 KB/s".to_owned()));
    assert_eq!(
        per_second(999_960).map(rate),
        Some("1000.0 KB/s".to_owned())
    );
}

#[test]
fn rates_from_a_megabyte_on_read_in_megabytes() {
    assert_eq!(per_second(2_449_999).map(rate), Some("2.4 MB/s".to_owned()));
    assert_eq!(per_second(2_450_000).map(rate), Some("2.5 MB/s".to_owned()));
}

#[test]
fn sensors_keep_the_decimals_of_the_vitals_extension() {
    assert_eq!(celsius(Celsius::from_millidegrees(52_125)), "52.1°C");
    assert_eq!(gigahertz(Gigahertz::from_megahertz(3_412.5)), "3.41 GHz");
}

#[test]
fn the_clock_shows_seconds_and_the_date_its_weekday() -> Result<(), jiff::Error> {
    let now: ZonedDateTime = "2026-12-17T09:05:07+01:00[Europe/Berlin]".parse()?;
    assert_eq!(clock(&now), "09:05:07");
    assert_eq!(date(&now), "Thu, 17 Dec");
    Ok(())
}

#[test]
fn artists_come_before_the_title() {
    let playing = NowPlaying {
        player: OwnedBusName::from(BusName::from(WellKnownName::from_static_str_unchecked(
            "org.mpris.MediaPlayer2.zen",
        ))),
        title: "Instant Crush".to_owned(),
        artists: vec!["Daft Punk".to_owned(), "Julian Casablancas".to_owned()],
        art: None,
        playback: Playback::Playing,
        can_go_previous: true,
        can_go_next: true,
        loop_status: None,
        shuffle: None,
    };
    assert_eq!(
        now_playing(&playing),
        "Daft Punk, Julian Casablancas ᛫ Instant Crush"
    );
}

#[test]
fn link_speeds_read_in_megabits_below_a_gigabit_and_gigabits_from_there() {
    let speed = |megabits| link_speed(BitsPerSecond::from_megabits(megabits));
    assert_eq!(speed(866), "866 Mbps");
    assert_eq!(speed(1000), "1 Gbps");
    assert_eq!(speed(2500), "2.5 Gbps");
}

#[test]
fn sizes_read_in_the_largest_binary_unit_they_fill_like_cliphist_names_them() {
    assert_eq!(binary_size(512), "512 B");
    assert_eq!(binary_size(412 * 1024), "412 KiB");
    assert_eq!(binary_size(2 * 1024 * 1024), "2 MiB");
    assert_eq!(binary_size(1024 * 1024 + 600 * 1024), "2 MiB");
}
