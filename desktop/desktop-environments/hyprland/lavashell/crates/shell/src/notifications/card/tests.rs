// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use hyprland_shell_data::notifications::Emphasis;

fn run(text: &str, bold: bool, italic: bool) -> TextRun {
    TextRun {
        text: text.to_owned(),
        emphasis: Emphasis { bold, italic },
    }
}

#[test]
fn emphasized_runs_become_spans_over_their_bytes() {
    let body = [
        run("Größe ", false, false),
        run("über", true, false),
        run(" alles ", false, false),
        run("jetzt", true, true),
    ];
    let (text, spans) = styled_body(&body);
    assert_eq!(text, "Größe über alles jetzt");
    let styled: Vec<_> = (spans.iter())
        .map(|span| (&text[span.range.clone()], span.weight, span.italic))
        .collect();
    assert_eq!(
        styled,
        [
            ("über", Some(FontWeight::BOLD), false),
            ("jetzt", Some(FontWeight::BOLD), true),
        ]
    );
}
