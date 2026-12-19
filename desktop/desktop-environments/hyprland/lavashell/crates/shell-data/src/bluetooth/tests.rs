// SPDX-License-Identifier: GPL-3.0-only
use super::fixtures::{HEADPHONES, adapter, device};
use super::{Bluetooth, BluetoothSummary, DeviceState, NotAnObjectPath, PairingCode};

fn bluetooth(adapters: Vec<super::Adapter>) -> Bluetooth {
    Bluetooth {
        adapters,
        prompt: None,
    }
}

#[test]
fn no_adapter_is_reported_as_such() {
    assert_eq!(bluetooth(Vec::new()).summary(), BluetoothSummary::NoAdapter);
}

#[test]
fn the_first_adapter_decides_on_or_off() -> Result<(), NotAnObjectPath> {
    let on = bluetooth(vec![adapter("/org/bluez/hci0", true, Vec::new())?]);
    assert_eq!(on.summary(), BluetoothSummary::On);
    let off = bluetooth(vec![adapter("/org/bluez/hci0", false, Vec::new())?]);
    assert_eq!(off.summary(), BluetoothSummary::Off);
    Ok(())
}

#[test]
fn a_device_connected_to_a_powered_adapter_is_named() -> Result<(), NotAnObjectPath> {
    let headphones = device("AC:80:0A:3B:5E:11", HEADPHONES, DeviceState::Connected)?;
    let adapters = vec![
        adapter("/org/bluez/hci0", false, Vec::new())?,
        adapter("/org/bluez/hci1", true, vec![headphones])?,
    ];
    assert_eq!(
        bluetooth(adapters).summary(),
        BluetoothSummary::Connected {
            device: HEADPHONES.to_owned()
        }
    );
    Ok(())
}

#[test]
fn a_device_on_a_powered_off_adapter_does_not_count() -> Result<(), NotAnObjectPath> {
    let headphones = device("AC:80:0A:3B:5E:11", HEADPHONES, DeviceState::Connected)?;
    let adapters = vec![adapter("/org/bluez/hci0", false, vec![headphones])?];
    assert_eq!(bluetooth(adapters).summary(), BluetoothSummary::Off);
    Ok(())
}

#[test]
fn a_disconnecting_device_still_counts_as_connected() -> Result<(), NotAnObjectPath> {
    let headphones = device("AC:80:0A:3B:5E:11", HEADPHONES, DeviceState::Disconnecting)?;
    let adapters = vec![adapter("/org/bluez/hci0", true, vec![headphones])?];
    assert_eq!(
        bluetooth(adapters).summary(),
        BluetoothSummary::Connected {
            device: HEADPHONES.to_owned()
        }
    );
    Ok(())
}

#[test]
fn a_pairing_code_keeps_its_leading_zeros() {
    assert_eq!(
        PairingCode::new(4_913).map(PairingCode::digits),
        Some("004913".to_owned())
    );
}

#[test]
fn a_pairing_code_holds_six_digits_at_most() {
    assert_eq!(PairingCode::new(1_000_000), None);
}
