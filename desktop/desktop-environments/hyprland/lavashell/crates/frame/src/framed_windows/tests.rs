// SPDX-License-Identifier: GPL-3.0-only
use super::*;

type TestResult = Result<(), hyprland_ipc::WindowAddressRefusal>;

fn client(address: &str, title: &str) -> Result<Client, hyprland_ipc::WindowAddressRefusal> {
    Ok(Client {
        address: address.parse()?,
        class: "org.gnome.Terminal".to_owned(),
        title: title.to_owned(),
    })
}

#[test]
fn a_title_bar_window_gets_no_title_bar_of_its_own() -> TestResult {
    let bar = Client {
        address: "0x5d9cc9f0e300".parse()?,
        class: FRAME_APP_ID.to_owned(),
        title: "0x5d9cc9cf1200".to_owned(),
    };
    let windows = FramedWindows::listed(vec![client("0x5d9cc9cf1200", "bash")?, bar]);
    assert_eq!(
        windows.addresses(),
        BTreeSet::from(["0x5d9cc9cf1200".parse()?])
    );
    Ok(())
}

#[test]
fn every_listed_window_is_framed_under_its_title() -> TestResult {
    let windows = FramedWindows::listed(vec![
        client("0x5d9cc9cf1200", "noah@triceratops: ~/Documents")?,
        client("0x5d9cc9e04a80", "Hyprland Wiki — Zen Browser")?,
    ]);
    let terminal = "0x5d9cc9cf1200".parse()?;
    let browser = "0x5d9cc9e04a80".parse()?;
    assert_eq!(windows.addresses(), BTreeSet::from([terminal, browser]));
    assert_eq!(
        windows.title(terminal),
        Some("noah@triceratops: ~/Documents")
    );
    Ok(())
}

#[test]
fn a_new_title_replaces_the_old_one_of_a_framed_window() -> TestResult {
    let mut windows = FramedWindows::listed(vec![client("0x5d9cc9cf1200", "bash")?]);
    let terminal = "0x5d9cc9cf1200".parse()?;
    windows.retitle(terminal, "vim TODO.md".to_owned());
    assert_eq!(windows.title(terminal), Some("vim TODO.md"));
    Ok(())
}

#[test]
fn a_title_of_a_window_that_is_not_listed_frames_nothing() -> TestResult {
    let mut windows = FramedWindows::listed(Vec::new());
    let unknown = "0x5d9cc9cf1200".parse()?;
    windows.retitle(unknown, "vim TODO.md".to_owned());
    assert_eq!(windows.addresses(), BTreeSet::new());
    assert_eq!(windows.title(unknown), None);
    Ok(())
}
