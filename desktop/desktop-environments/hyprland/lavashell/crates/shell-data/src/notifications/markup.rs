// SPDX-License-Identifier: GPL-3.0-only
use roxmltree::{Document, Node};

// https://specifications.freedesktop.org/notification-spec/1.2/markup.html (checked 2026-12-19)
const BOLD: &str = "b";
const ITALIC: &str = "i";
const WRAPPER: &str = "markup";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRun {
    pub text: String,
    pub emphasis: Emphasis,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Emphasis {
    pub bold: bool,
    pub italic: bool,
}

pub fn text_runs(markup: &str) -> Vec<TextRun> {
    let wrapped = format!("<{WRAPPER}>{markup}</{WRAPPER}>");
    match Document::parse(&wrapped) {
        Ok(document) => {
            let mut runs = Vec::new();
            collect(document.root_element(), Emphasis::default(), &mut runs);
            runs
        }
        Err(failure) => {
            log::debug!("a notification body is no markup, so it is shown as written: {failure}");
            vec![TextRun {
                text: markup.to_owned(),
                emphasis: Emphasis::default(),
            }]
        }
    }
}

fn collect(element: Node<'_, '_>, emphasis: Emphasis, runs: &mut Vec<TextRun>) {
    for child in element.children() {
        if child.is_element() {
            let name = child.tag_name().name();
            let inner = Emphasis {
                bold: emphasis.bold || name == BOLD,
                italic: emphasis.italic || name == ITALIC,
            };
            collect(child, inner, runs);
        } else if let Some(text) = child.is_text().then(|| child.text()).flatten() {
            runs.push(TextRun {
                text: text.to_owned(),
                emphasis,
            });
        }
    }
}
