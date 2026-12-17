// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn a_name_selects_the_special_workspace_of_that_name() -> Result<(), SpecialWorkspaceRefusal> {
    let workspace: SpecialWorkspace = "minimized".parse()?;
    assert_eq!(workspace.selector(), "special:minimized");
    Ok(())
}

#[test]
fn an_empty_name_is_refused() {
    assert!(matches!(
        "".parse::<SpecialWorkspace>(),
        Err(SpecialWorkspaceRefusal::Unnamed)
    ));
}

#[test]
fn a_name_that_could_end_the_quoted_selector_is_refused() {
    assert!(matches!(
        "minimized\" }) hl.exec_cmd(\"".parse::<SpecialWorkspace>(),
        Err(SpecialWorkspaceRefusal::Character { character: '"', .. })
    ));
}
