// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::network::{
    Device, JoinFailure, Route, WifiBand, WifiGeneration, WifiNetwork, WifiSecurity,
};
use hyprland_shell_data::quantity::Percent;

const SEPARATOR: &str = " • ";
const DEFAULT_ROUTE: &str = "Default route";

pub fn device_name(device: &Device) -> &str {
    (device.connection.as_deref())
        .filter(|_| device.connected)
        .unwrap_or(&device.interface)
}

pub const fn connection_state(connected: bool) -> &'static str {
    if connected {
        "Connected"
    } else {
        "Disconnected"
    }
}

pub fn network_summary(network: &WifiNetwork) -> String {
    joined_parts([
        Some(security(network.security).to_owned()),
        network.band.map(|shown| band(shown).to_owned()),
        network.generation.map(|shown| generation(shown).to_owned()),
    ])
}

pub fn network_signal_summary(network: &WifiNetwork) -> String {
    joined_parts([
        Some(security(network.security).to_owned()),
        network.band.map(|shown| band(shown).to_owned()),
        network
            .signal
            .map(|level| format!("{} signal", signal(level))),
    ])
}

pub fn signal(level: Percent) -> String {
    format!("{:.0}%", level.value())
}

pub fn route_destination(route: &Route) -> String {
    let destination = route.destination;
    if destination.is_default() {
        DEFAULT_ROUTE.to_owned()
    } else {
        format!("{}/{}", destination.address, destination.prefix)
    }
}

pub fn route_summary(route: &Route) -> Option<String> {
    let via = route.via.map(|via| format!("via {via}"));
    let metric = route.metric.map(|metric| format!("metric {metric}"));
    Some(joined_parts([via, metric])).filter(|summary| !summary.is_empty())
}

fn joined_parts(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let present: Vec<String> = parts.into_iter().flatten().collect();
    present.join(SEPARATOR)
}

pub const fn security(security: WifiSecurity) -> &'static str {
    match security {
        WifiSecurity::Open => "Open",
        WifiSecurity::Wep => "WEP",
        WifiSecurity::Wpa => "WPA",
        WifiSecurity::Wpa2 => "WPA2",
        WifiSecurity::Wpa3 => "WPA3",
        WifiSecurity::Enterprise => "Enterprise",
    }
}

pub const fn band(band: WifiBand) -> &'static str {
    match band {
        WifiBand::TwoPointFour => "2.4G",
        WifiBand::Five => "5G",
        WifiBand::Six => "6G",
    }
}

const fn generation(generation: WifiGeneration) -> &'static str {
    match generation {
        WifiGeneration::Four => "WiFi 4",
        WifiGeneration::Five => "WiFi 5",
        WifiGeneration::Six => "WiFi 6",
        WifiGeneration::SixE => "WiFi 6E",
        WifiGeneration::Seven => "WiFi 7",
    }
}

pub const fn join_failure(failure: JoinFailure) -> &'static str {
    match failure {
        JoinFailure::PasswordRejected => "Wrong password",
        JoinFailure::ConnectionFailed => "Connection failed",
    }
}
