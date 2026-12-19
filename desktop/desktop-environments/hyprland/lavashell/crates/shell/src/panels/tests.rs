// SPDX-License-Identifier: GPL-3.0-only
use super::{OpenPanels, Panel, host};

#[test]
fn toggling_a_panel_opens_it_and_toggling_again_closes_it() {
    let open = OpenPanels::new();
    open.toggle(Panel::QuickSettings);
    assert!(open.is_open(Panel::QuickSettings));
    open.toggle(Panel::QuickSettings);
    assert!(!open.peek_any_open());
}

#[test]
fn closing_all_panels_leaves_none_open() {
    let open = OpenPanels::new();
    open.toggle(Panel::QuickSettings);
    open.toggle(Panel::Audio);
    open.close_all();
    assert!(!open.peek_any_open());
}

#[test]
fn quick_settings_audio_and_network_are_drawn_by_the_shell_itself() {
    for panel in [Panel::QuickSettings, Panel::Audio, Panel::Network] {
        assert!(host::hosts(panel), "{panel:?} opens in quickshell");
    }
    assert!(
        !host::hosts(Panel::Bluetooth),
        "Bluetooth still opens in quickshell"
    );
}
