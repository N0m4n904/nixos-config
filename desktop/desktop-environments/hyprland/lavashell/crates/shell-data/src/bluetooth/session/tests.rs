// SPDX-License-Identifier: GPL-3.0-only
use super::super::{
    DeviceFailure, DeviceId, NotAnObjectPath, PairingCode, PairingPrompt, PromptKind,
};
use super::{DeviceActivity, Session};

fn pixel() -> Result<DeviceId, NotAnObjectPath> {
    "/org/bluez/hci0/dev_A4_C3_F0_85_1D_2E".parse()
}

fn comparing(device: DeviceId) -> PairingPrompt {
    PairingPrompt {
        device,
        code: PairingCode(482_913),
        kind: PromptKind::Compare,
    }
}

#[test]
fn a_new_attempt_clears_the_last_failure() -> Result<(), NotAnObjectPath> {
    let mut session = Session::default();
    session.fail(pixel()?, DeviceFailure::PairingFailed);
    session.begin(pixel()?, DeviceActivity::Pairing);
    assert_eq!(session.failure(&pixel()?), None);
    assert_eq!(session.activity(&pixel()?), Some(DeviceActivity::Pairing));
    Ok(())
}

#[test]
fn a_call_replaced_by_another_is_not_current_when_it_finishes() -> Result<(), NotAnObjectPath> {
    let mut session = Session::default();
    session.begin(pixel()?, DeviceActivity::Connecting);
    session.begin(pixel()?, DeviceActivity::Disconnecting);
    assert!(!session.finish(&pixel()?, DeviceActivity::Connecting));
    assert!(session.finish(&pixel()?, DeviceActivity::Disconnecting));
    assert_eq!(session.activity(&pixel()?), None);
    Ok(())
}

#[test]
fn refusing_a_code_stops_the_pairing_and_hands_back_the_answer() -> Result<(), NotAnObjectPath> {
    let mut session = Session::default();
    let (answer, answered) = async_channel::bounded(1);
    session.begin(pixel()?, DeviceActivity::Pairing);
    session.ask(comparing(pixel()?), Some(answer));
    let refused = session.stop_pairing(&pixel()?);
    assert!(refused.is_some_and(|answer| answer.try_send(false).is_ok()));
    assert_eq!(answered.try_recv(), Ok(false));
    assert_eq!(session.prompt(), None);
    assert!(!session.finish(&pixel()?, DeviceActivity::Pairing));
    Ok(())
}

#[test]
fn a_prompt_for_another_device_is_kept() -> Result<(), NotAnObjectPath> {
    let mut session = Session::default();
    let other: DeviceId = "/org/bluez/hci0/dev_F8_5C_7D_12_9A_40".parse()?;
    session.ask(comparing(other), None);
    assert!(session.take_answer(&pixel()?).is_none());
    assert!(session.prompt().is_some());
    Ok(())
}

#[test]
fn a_finished_pairing_takes_its_prompt_away() -> Result<(), NotAnObjectPath> {
    let mut session = Session::default();
    session.begin(pixel()?, DeviceActivity::Pairing);
    session.ask(comparing(pixel()?), None);
    assert!(session.finish(&pixel()?, DeviceActivity::Pairing));
    assert_eq!(session.prompt(), None);
    Ok(())
}
