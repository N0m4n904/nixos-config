// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use hyprland_shell_data::media::NowPlaying;
use hyprland_shell_data::quantity::{BytesPerSecond, Celsius, Fraction, Gigahertz, Percent};
use jiff::ZonedDateTime;

const BYTES_PER_KILOBYTE: u64 = 1_000;
const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const TENTHS: u64 = 10;
const ARTIST_SEPARATOR: &str = ", ";
const ARTIST_BEFORE_TITLE: &str = " ᛫ ";
const CLOCK: &str = "%H:%M:%S";
const DATE: &str = "%a, %-d %b";

pub fn celsius(temperature: Celsius) -> String {
    format!("{:.1}°C", temperature.degrees())
}

pub fn fraction(share: Fraction) -> String {
    format!("{:.1}%", share.percent())
}

pub fn percent(level: Percent) -> String {
    format!("{:.1}%", level.value())
}

pub fn gigahertz(frequency: Gigahertz) -> String {
    format!("{:.2} GHz", frequency.value())
}

pub fn rate(throughput: BytesPerSecond) -> String {
    let bytes = throughput.bytes();
    let (tenth, unit) = if bytes >= BYTES_PER_MEGABYTE {
        (BYTES_PER_MEGABYTE / TENTHS, "MB/s")
    } else {
        (BYTES_PER_KILOBYTE / TENTHS, "KB/s")
    };
    let tenths = bytes.saturating_add(tenth / 2) / tenth;
    format!("{}.{} {unit}", tenths / TENTHS, tenths % TENTHS)
}

pub fn clock(now: &ZonedDateTime) -> String {
    now.strftime(CLOCK).to_string()
}

pub fn date(now: &ZonedDateTime) -> String {
    now.strftime(DATE).to_string()
}

pub fn now_playing(playing: &NowPlaying) -> String {
    if playing.artists.is_empty() {
        return playing.title.clone();
    }
    let artists = playing.artists.join(ARTIST_SEPARATOR);
    format!("{artists}{ARTIST_BEFORE_TITLE}{}", playing.title)
}
