// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const ULTRAWIDE: &str = r#"[{
    "id": 1,
    "name": "DP-2",
    "description": "Dell Inc. Dell AW3423DW #GTIYMxgwABhF",
    "activeWorkspace": { "address": "2", "id": 2, "type": "normal", "name": "2" },
    "specialWorkspace": { "address": "", "type": "", "name": "" },
    "focused": true
}]"#;

#[test]
fn a_monitor_keeps_its_name_description_shown_workspace_and_focus() -> Result<(), RequestError> {
    assert_eq!(
        Monitor::list_from_json(ULTRAWIDE)?,
        [Monitor {
            name: "DP-2".to_owned(),
            description: "Dell Inc. Dell AW3423DW #GTIYMxgwABhF".to_owned(),
            active_workspace: NormalWorkspace {
                id: 2,
                name: "2".to_owned(),
            },
            focused: true,
        }]
    );
    Ok(())
}

#[test]
fn a_monitor_without_a_shown_workspace_makes_the_list_unreadable() {
    let broken = r#"[{ "description": "Dell" }]"#;
    assert!(matches!(
        Monitor::list_from_json(broken),
        Err(RequestError::Monitors(_))
    ));
}
