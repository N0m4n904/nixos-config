// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::apps::{DesktopId, DesktopIdRefusal};

fn app(
    file_name: &str,
    name: &str,
    description: &str,
    keywords: &[&str],
) -> Result<App, DesktopIdRefusal> {
    Ok(App {
        id: DesktopId::from_file_name(file_name)?,
        file: file_name.into(),
        name: name.to_owned(),
        description: (!description.is_empty()).then(|| description.to_owned()),
        keywords: keywords.iter().map(|&keyword| keyword.to_owned()).collect(),
        icon: None,
    })
}

fn installed() -> Result<Vec<App>, DesktopIdRefusal> {
    Ok(vec![
        app(
            "org.gnome.Calculator.desktop",
            "Calculator",
            "Perform arithmetic, scientific or financial calculations",
            &["calculation", "arithmetic"],
        )?,
        app("codium.desktop", "VSCodium", "Text Editor", &[])?,
        app(
            "org.gnome.gedit.desktop",
            "gedit",
            "Edit text files",
            &["Text", "Editor"],
        )?,
        app("idea.desktop", "IntelliJ IDEA", "", &[])?,
        app(
            "onlyoffice.desktop",
            "ONLYOFFICE",
            "Document Editor",
            &["Text", "Spreadsheet"],
        )?,
        app(
            "steam.desktop",
            "Steam",
            "Application for managing and playing games on Steam",
            &[],
        )?,
        app(
            "org.telegram.desktop.desktop",
            "Telegram",
            "New era of messaging",
            &[],
        )?,
        app(
            "org.gnome.Terminal.desktop",
            "Terminal",
            "Use the command line",
            &["shell", "prompt"],
        )?,
    ])
}

fn names(found: &[&App]) -> Vec<String> {
    found.iter().map(|app| app.name.clone()).collect()
}

#[test]
fn names_starting_with_the_text_come_before_descriptions_and_names_containing_it()
-> Result<(), DesktopIdRefusal> {
    let apps = installed()?;
    let found = SearchText::new("te").map(|text| search(&apps, &text));
    assert_eq!(
        found.as_deref().map(names),
        Some(
            [
                "Telegram",
                "Terminal",
                "gedit",
                "ONLYOFFICE",
                "VSCodium",
                "IntelliJ IDEA",
                "Steam"
            ]
            .map(str::to_owned)
            .to_vec()
        )
    );
    Ok(())
}

#[test]
fn case_and_surrounding_space_do_not_change_what_is_found() -> Result<(), DesktopIdRefusal> {
    let apps = installed()?;
    let found = |typed: &str| SearchText::new(typed).map(|text| names(&search(&apps, &text)));
    assert_eq!(found("  TERM "), found("term"));
    assert_eq!(found("term"), Some(vec!["Terminal".to_owned()]));
    Ok(())
}

#[test]
fn a_text_matches_a_description_only_where_a_word_starts() -> Result<(), DesktopIdRefusal> {
    let apps = installed()?;
    let found = |typed: &str| SearchText::new(typed).map(|text| names(&search(&apps, &text)));
    assert_eq!(found("command li"), Some(vec!["Terminal".to_owned()]));
    assert_eq!(found("ommand"), Some(Vec::new()));
    Ok(())
}

#[test]
fn a_blank_text_searches_nothing() {
    assert_eq!(SearchText::new(" \t"), None);
}

#[test]
fn the_match_kind_ranks_name_start_first_and_name_contains_last() {
    let text = SearchText::new("term");
    let kinds = text.map(|text| {
        [
            text.match_kind("Terminal", []),
            text.match_kind("Console", ["Terminal emulator"]),
            text.match_kind("Xterm", []),
            text.match_kind("Files", ["Browse files"]),
        ]
    });
    assert_eq!(
        kinds,
        Some([
            Some(MatchKind::NameStart),
            Some(MatchKind::WordStart),
            Some(MatchKind::NameContains),
            None,
        ])
    );
    assert!(MatchKind::NameStart < MatchKind::WordStart);
    assert!(MatchKind::WordStart < MatchKind::NameContains);
}
