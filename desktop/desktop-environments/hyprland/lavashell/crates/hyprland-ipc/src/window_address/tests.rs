// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn an_address_reads_with_its_0x_prefix_and_writes_it_back() -> Result<(), WindowAddressRefusal> {
    let address: WindowAddress = "0x5d9cc9cf1200".parse()?;
    assert_eq!(address, WindowAddress(0x5d9c_c9cf_1200));
    assert_eq!(address.to_string(), "0x5d9cc9cf1200");
    assert_eq!(address.selector(), "address:0x5d9cc9cf1200");
    Ok(())
}

#[test]
fn an_address_without_0x_is_refused_where_hyprland_writes_one() {
    assert!(matches!(
        "5d9cc9cf1200".parse::<WindowAddress>(),
        Err(WindowAddressRefusal::NoHexPrefix(text)) if text == "5d9cc9cf1200"
    ));
}

#[test]
fn an_event_field_carries_the_bare_hexadecimal_digits() -> Result<(), WindowAddressRefusal> {
    assert_eq!(
        WindowAddress::from_event_field("5d9cc9cf1200")?,
        WindowAddress(0x5d9c_c9cf_1200)
    );
    assert!(matches!(
        WindowAddress::from_event_field("terminal"),
        Err(WindowAddressRefusal::NotHex { .. })
    ));
    Ok(())
}
