// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use settings::MonitorDescription;

const DELL: &str = "Dell Inc. Dell AW3423DW #ABC123";
const BENQ: &str = "BNQ BenQ GW2480 #DEF456";

fn main_monitor() -> MonitorDescription {
    MonitorDescription("Dell Inc. Dell AW3423DW".to_owned())
}

#[test]
fn only_the_main_monitor_shows_the_password_field_while_it_is_connected() {
    let main = main_monitor();
    assert!(shows_column(Some(&main), true, Some(DELL)));
    assert!(!shows_column(Some(&main), true, Some(BENQ)));
    assert!(!shows_column(Some(&main), true, None));
}

#[test]
fn every_monitor_shows_the_password_field_without_a_connected_main_monitor() {
    assert!(shows_column(Some(&main_monitor()), false, Some(BENQ)));
    assert!(shows_column(None, true, Some(BENQ)));
}
