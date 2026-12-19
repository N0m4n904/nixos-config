// SPDX-License-Identifier: GPL-3.0-only
use super::StoredSettings;
use std::collections::HashMap;
use zbus::zvariant::{OwnedValue, Value};

fn settings(sections: &[(&str, &[(&str, &str)])]) -> Result<StoredSettings, zbus::zvariant::Error> {
    let section = |entries: &[(&str, &str)]| {
        (entries.iter())
            .map(|&(key, value)| Ok((key.to_owned(), OwnedValue::try_from(Value::from(value))?)))
            .collect::<Result<HashMap<_, _>, zbus::zvariant::Error>>()
    };
    let sections = (sections.iter())
        .map(|&(name, entries)| Ok((name.to_owned(), section(entries)?)))
        .collect::<Result<_, zbus::zvariant::Error>>()?;
    Ok(StoredSettings(sections))
}

#[test]
fn a_new_secret_replaces_only_the_stored_secret() -> Result<(), zbus::zvariant::Error> {
    let stored = settings(&[
        ("connection", &[("id", "Vodafone-A3F2")]),
        (
            "802-11-wireless-security",
            &[("key-mgmt", "wpa-psk"), ("psk", "old")],
        ),
    ])?;
    let newer = settings(&[("802-11-wireless-security", &[("psk", "new")])])?;
    let expected = settings(&[
        ("connection", &[("id", "Vodafone-A3F2")]),
        (
            "802-11-wireless-security",
            &[("key-mgmt", "wpa-psk"), ("psk", "new")],
        ),
    ])?;
    assert_eq!(stored.overridden_by(newer), expected);
    Ok(())
}
