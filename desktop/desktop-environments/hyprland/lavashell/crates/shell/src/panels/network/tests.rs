// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, ShownPage, shown_page};
use hyprland_shell_data::network::{
    Addresses, Device, Medium, Network, WifiNetwork, WifiNetworks, WifiSecurity,
};

fn fritz_box() -> WifiNetwork {
    WifiNetwork {
        name: "FRITZ!Box 7590 KL".to_owned(),
        bssid: "3C:A6:2F:11:22:33".to_owned(),
        signal: None,
        band: None,
        channel: None,
        generation: None,
        security: WifiSecurity::Wpa2,
        saved: false,
    }
}

fn wifi_device(joined: Option<WifiNetwork>) -> Device {
    Device {
        interface: "wlp15s0".to_owned(),
        medium: Medium::Wifi(WifiNetworks {
            nearby: vec![fritz_box()],
            joined,
            scanning: false,
        }),
        connected: false,
        connection: None,
        primary: false,
        speed: None,
        mac: None,
        addresses: Addresses::default(),
    }
}

fn network(devices: Vec<Device>) -> Network {
    Network {
        connected: false,
        wifi: None,
        ethernet: None,
        devices,
    }
}

fn joining_fritz_box() -> Vec<Page> {
    vec![
        Page::Devices,
        Page::WifiList {
            interface: "wlp15s0".to_owned(),
        },
        Page::Join {
            interface: "wlp15s0".to_owned(),
            network: fritz_box(),
            retrying: false,
        },
    ]
}

#[test]
fn the_join_page_stays_until_its_network_is_joined() {
    let pages = joining_fritz_box();
    let waiting = network(vec![wifi_device(None)]);
    assert!(matches!(
        shown_page(&pages, Some(&waiting)),
        (2, ShownPage::Join(..))
    ));
    let joined = network(vec![wifi_device(Some(fritz_box()))]);
    assert!(matches!(
        shown_page(&pages, Some(&joined)),
        (1, ShownPage::WifiList(..))
    ));
}

#[test]
fn pages_of_a_vanished_device_fall_back_to_the_devices() {
    let pages = joining_fritz_box();
    assert!(matches!(
        shown_page(&pages, Some(&network(Vec::new()))),
        (0, ShownPage::Devices)
    ));
    assert!(matches!(shown_page(&pages, None), (0, ShownPage::Devices)));
}
