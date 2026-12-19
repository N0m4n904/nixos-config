// SPDX-License-Identifier: GPL-3.0-only
use super::access_point::AccessPointReading;
use super::{Passphrase, PendingScans, WifiBand, WifiGeneration, WifiSecurity, nearby, network};
use crate::quantity::{BitsPerSecond, Percent};
use zbus::zvariant::OwnedObjectPath;

fn point(ssid: &str, signal: f64, frequency: u32) -> AccessPointReading {
    AccessPointReading {
        path: OwnedObjectPath::default(),
        ssid: ssid.as_bytes().to_vec(),
        signal: Percent::new(signal),
        frequency,
        bssid: format!("AA:BB:CC:00:00:{signal:02}"),
        max_bitrate: BitsPerSecond::from_megabits(1201),
        security: WifiSecurity::Wpa2,
    }
}

#[test]
fn nearby_networks_come_strongest_first_once_per_name() {
    let points = [
        point("Vodafone-A3F2", 61.0, 2437),
        point("FRITZ!Box 7590 KL", 42.0, 2412),
        point("FRITZ!Box 7590 KL", 78.0, 5500),
        point("", 90.0, 2462),
    ];
    let listed: Vec<(String, Option<WifiBand>)> = (nearby(&points, &[]).into_iter())
        .map(|network| (network.name, network.band))
        .collect();
    assert_eq!(
        listed,
        vec![
            ("FRITZ!Box 7590 KL".to_owned(), Some(WifiBand::Five)),
            ("Vodafone-A3F2".to_owned(), Some(WifiBand::TwoPointFour)),
        ]
    );
}

#[test]
fn a_network_with_a_saved_connection_is_marked_saved() {
    let saved = [b"FRITZ!Box 7590 KL".to_vec()];
    let fritz = network(&point("FRITZ!Box 7590 KL", 78.0, 5500), &saved);
    let vodafone = network(&point("Vodafone-A3F2", 61.0, 2437), &saved);
    assert_eq!(fritz.map(|network| network.saved), Some(true));
    assert_eq!(vodafone.map(|network| network.saved), Some(false));
}

#[test]
fn channels_follow_the_band_of_the_frequency() {
    let channel = |frequency| WifiBand::of(frequency).map(|band| band.channel(frequency));
    assert_eq!(channel(2412), Some(1));
    assert_eq!(channel(2484), Some(14));
    assert_eq!(channel(5500), Some(100));
    assert_eq!(channel(5975), Some(5));
    assert_eq!(channel(900), None);
}

#[test]
fn security_names_the_strongest_key_management() {
    assert_eq!(WifiSecurity::from_flags(0x1, 0, 0x188), WifiSecurity::Wpa2);
    assert_eq!(WifiSecurity::from_flags(0x1, 0, 0x588), WifiSecurity::Wpa3);
    assert_eq!(WifiSecurity::from_flags(0x1, 0x144, 0), WifiSecurity::Wpa);
    assert_eq!(
        WifiSecurity::from_flags(0x1, 0, 0x288),
        WifiSecurity::Enterprise
    );
    assert_eq!(WifiSecurity::from_flags(0x1, 0, 0), WifiSecurity::Wep);
    assert_eq!(WifiSecurity::from_flags(0, 0, 0), WifiSecurity::Open);
}

#[test]
fn the_generation_is_guessed_from_band_and_fastest_rate() {
    let guess =
        |band, megabits| WifiGeneration::guessed(band, BitsPerSecond::from_megabits(megabits));
    assert_eq!(guess(WifiBand::Five, 1201), Some(WifiGeneration::Six));
    assert_eq!(
        guess(WifiBand::TwoPointFour, 144),
        Some(WifiGeneration::Four)
    );
    assert_eq!(guess(WifiBand::TwoPointFour, 54), None);
    assert_eq!(guess(WifiBand::Six, 1201), Some(WifiGeneration::SixE));
    assert_eq!(guess(WifiBand::Six, 2882), Some(WifiGeneration::Seven));
}

#[test]
fn a_passphrase_needs_eight_characters_and_hides_itself() {
    assert_eq!(Passphrase::new("seven77".to_owned()), None);
    let passphrase = Passphrase::new("Gäste-2026".to_owned());
    assert_eq!(
        passphrase.map(|passphrase| format!("{passphrase:?}")),
        Some("Passphrase(..)".to_owned())
    );
}

#[test]
fn a_device_scans_until_its_last_scan_moves_on() {
    let scans = PendingScans::default();
    scans.0.borrow_mut().extend([("wlp15s0".to_owned(), 1_000)]);
    assert!(scans.scanning("wlp15s0", 1_000));
    assert!(!scans.scanning("wlp15s0", 4_000));
    assert!(!scans.scanning("wlp15s0", 1_000));
}
