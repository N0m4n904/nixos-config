// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, ShownPage, shown_page};
use hyprland_shell_data::bluetooth::{
    Adapter, Bluetooth, Device, DeviceId, DeviceKind, DeviceState, DeviceSwitches, NotAnObjectPath,
    PairingCode, PairingPrompt, PromptKind,
};

const SPEAKER: &str = "/org/bluez/hci0/dev_F8_5C_7D_12_9A_40";

fn adapter(path: &str, devices: Vec<Device>) -> Result<Adapter, NotAnObjectPath> {
    Ok(Adapter {
        id: path.parse()?,
        name: "triceratops".to_owned(),
        powered: true,
        discoverable: false,
        discovering: false,
        devices,
    })
}

fn speaker(state: DeviceState) -> Result<Device, NotAnObjectPath> {
    Ok(Device {
        id: SPEAKER.parse()?,
        address: "F8:5C:7D:12:9A:40".to_owned(),
        name: "JBL Flip 6".to_owned(),
        device_name: None,
        icon: Some("audio-card".to_owned()),
        kind: DeviceKind::Speaker,
        state,
        paired: false,
        bonded: false,
        switches: DeviceSwitches::default(),
        battery: None,
        failure: None,
    })
}

fn bluetooth(adapters: Vec<Adapter>, prompt: Option<PairingPrompt>) -> Bluetooth {
    Bluetooth { adapters, prompt }
}

fn pairing_speaker() -> Result<Vec<Page>, NotAnObjectPath> {
    Ok(vec![
        Page::Start,
        Page::Pair {
            device: SPEAKER.parse()?,
        },
    ])
}

#[test]
fn the_start_page_skips_the_adapters_when_there_is_only_one() -> Result<(), NotAnObjectPath> {
    let pages = [Page::Start];
    assert!(matches!(
        shown_page(&pages, None),
        (0, ShownPage::NoAdapters)
    ));
    let one = bluetooth(vec![adapter("/org/bluez/hci0", Vec::new())?], None);
    assert!(matches!(
        shown_page(&pages, Some(&one)),
        (0, ShownPage::Devices { chosen: false, .. })
    ));
    let two = bluetooth(
        vec![
            adapter("/org/bluez/hci0", Vec::new())?,
            adapter("/org/bluez/hci1", Vec::new())?,
        ],
        None,
    );
    assert!(matches!(
        shown_page(&pages, Some(&two)),
        (0, ShownPage::Adapters([_, _]))
    ));
    Ok(())
}

#[test]
fn the_pair_page_stays_until_its_device_connects() -> Result<(), NotAnObjectPath> {
    let pages = pairing_speaker()?;
    let pairing = bluetooth(
        vec![adapter(
            "/org/bluez/hci0",
            vec![speaker(DeviceState::Pairing)?],
        )?],
        None,
    );
    assert!(matches!(
        shown_page(&pages, Some(&pairing)),
        (1, ShownPage::Pair(_, None))
    ));
    let connected = bluetooth(
        vec![adapter(
            "/org/bluez/hci0",
            vec![speaker(DeviceState::Connected)?],
        )?],
        None,
    );
    assert!(matches!(
        shown_page(&pages, Some(&connected)),
        (0, ShownPage::Devices { .. })
    ));
    Ok(())
}

#[test]
fn the_pair_page_shows_only_the_code_of_its_own_device() -> Result<(), NotAnObjectPath> {
    let pages = pairing_speaker()?;
    let prompt = |device: DeviceId| {
        PairingCode::new(482_913).map(|code| PairingPrompt {
            device,
            code,
            kind: PromptKind::Compare,
        })
    };
    let devices = vec![speaker(DeviceState::Pairing)?];
    let own = bluetooth(
        vec![adapter("/org/bluez/hci0", devices.clone())?],
        prompt(SPEAKER.parse()?),
    );
    assert!(matches!(
        shown_page(&pages, Some(&own)),
        (1, ShownPage::Pair(_, Some(_)))
    ));
    let other = bluetooth(
        vec![adapter("/org/bluez/hci0", devices)?],
        prompt("/org/bluez/hci0/dev_A4_C3_F0_85_1D_2E".parse()?),
    );
    assert!(matches!(
        shown_page(&pages, Some(&other)),
        (1, ShownPage::Pair(_, None))
    ));
    Ok(())
}

#[test]
fn the_details_of_a_forgotten_device_fall_back_to_the_list() -> Result<(), NotAnObjectPath> {
    let pages = [
        Page::Start,
        Page::Details {
            device: SPEAKER.parse()?,
        },
    ];
    let forgotten = bluetooth(vec![adapter("/org/bluez/hci0", Vec::new())?], None);
    assert!(matches!(
        shown_page(&pages, Some(&forgotten)),
        (0, ShownPage::Devices { .. })
    ));
    Ok(())
}
