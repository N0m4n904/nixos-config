// SPDX-License-Identifier: GPL-3.0-only
use super::{AddressData, Destination, IpConfigReading, Route, RouteData, addresses};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

fn address(text: &str) -> AddressData {
    AddressData {
        address: Some(text.to_owned()),
    }
}

fn route(dest: &str, prefix: u32, next_hop: Option<&str>, metric: u32) -> RouteData {
    RouteData {
        dest: Some(dest.to_owned()),
        prefix: Some(prefix),
        next_hop: next_hop.map(str::to_owned),
        metric: Some(metric),
    }
}

#[test]
fn the_details_show_the_first_address_and_a_global_ipv6_address() {
    let ipv4 = IpConfigReading {
        addresses: vec![address("192.168.178.42")],
        gateway: "192.168.178.1".to_owned(),
        routes: Vec::new(),
    };
    let ipv6 = IpConfigReading {
        addresses: vec![
            address("fe80::9e6b:ff:fe4a:1ed3"),
            address("2a02:8109:b6c0:4f00::1a2b"),
        ],
        gateway: "fe80::1".to_owned(),
        routes: Vec::new(),
    };
    let shown = addresses(&ipv4, &ipv6);
    assert_eq!(shown.ipv4, Some(Ipv4Addr::new(192, 168, 178, 42)));
    assert_eq!(
        shown.ipv6,
        Some(Ipv6Addr::new(
            0x2a02, 0x8109, 0xb6c0, 0x4f00, 0, 0, 0, 0x1a2b
        ))
    );
    assert_eq!(
        shown.gateway,
        Some(IpAddr::V4(Ipv4Addr::new(192, 168, 178, 1)))
    );
}

#[test]
fn routes_keep_destination_via_and_metric_and_skip_unreadable_ones() {
    let ipv4 = IpConfigReading {
        addresses: Vec::new(),
        gateway: String::new(),
        routes: vec![
            route("0.0.0.0", 0, Some("192.168.178.1"), 100),
            route("192.168.178.0", 24, None, 100),
            route("not an address", 8, None, 100),
        ],
    };
    let shown = addresses(&ipv4, &IpConfigReading::default());
    assert_eq!(
        shown.routes,
        vec![
            Route {
                destination: Destination {
                    address: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                    prefix: 0,
                },
                via: Some(IpAddr::V4(Ipv4Addr::new(192, 168, 178, 1))),
                metric: Some(100),
            },
            Route {
                destination: Destination {
                    address: IpAddr::V4(Ipv4Addr::new(192, 168, 178, 0)),
                    prefix: 24,
                },
                via: None,
                metric: Some(100),
            },
        ]
    );
    assert!(shown.routes[0].destination.is_default());
    assert_eq!(shown.gateway, None);
}
