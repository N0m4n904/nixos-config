// SPDX-License-Identifier: GPL-3.0-only
use super::{NewConnection, Passphrase};
use std::collections::HashMap;
use zbus::zvariant::serialized::Context;
use zbus::zvariant::{LE, OwnedValue, to_bytes};

type Settings = HashMap<String, HashMap<String, OwnedValue>>;

fn sent(connection: &NewConnection) -> Result<Settings, zbus::zvariant::Error> {
    to_bytes(Context::new_dbus(LE, 0), connection)?
        .deserialize()
        .map(|(settings, _)| settings)
}

#[test]
fn an_open_network_is_joined_without_settings() -> Result<(), zbus::zvariant::Error> {
    assert_eq!(sent(&NewConnection::protected_by(None))?, Settings::new());
    Ok(())
}

#[test]
fn a_secured_network_gets_its_passphrase_as_psk() -> Result<(), zbus::zvariant::Error> {
    let passphrase = Passphrase::new("correct horse".to_owned());
    let settings = sent(&NewConnection::protected_by(passphrase))?;
    let psk = (settings.get("802-11-wireless-security"))
        .and_then(|security| security.get("psk"))
        .and_then(|psk| String::try_from(psk.clone()).ok());
    assert_eq!(psk.as_deref(), Some("correct horse"));
    Ok(())
}
