// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::actions::Actions;
use crate::bar::button::{self, BarButton, ButtonSize};
use crate::icons;
use crate::sources::ShownNotification;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::notifications::{NotificationCommand, TextRun, Urgency};
use lavashell::prelude::*;

const WIDTH: Dp = Dp::new(380.0);
const ROUNDING: Dp = Dp::new(18.0);
const PADDING: Dp = Dp::new(12.0);
const STRIPE_ROOM: Dp = Dp::new(4.0);
const ICON: Dp = Dp::new(24.0);
const LINE_GAP: Dp = Dp::new(2.0);
const BODY_LINES: usize = 4;
const CLOSE: ButtonSize = ButtonSize {
    diameter: Dp::new(20.0),
    icon: Dp::new(13.0),
};
const STRIPE_OFFSET: Point = Point::new(Dp::new(3.0), Dp::ZERO);
const LOW_STRIPE: Shadow = constant!(Shadow::new(tint::MUTED, Dp::ZERO, STRIPE_OFFSET)).inset(true);
const NORMAL_STRIPE: Shadow =
    constant!(Shadow::new(tint::BLUE, Dp::ZERO, STRIPE_OFFSET)).inset(true);
const CRITICAL_STRIPE: Shadow =
    constant!(Shadow::new(tint::RED, Dp::ZERO, STRIPE_OFFSET)).inset(true);

pub fn compose(ui: &mut Ui, shown: &ShownNotification, actions: &Actions) {
    let ShownNotification { notification, icon } = shown;
    let content = &notification.content;
    let card = Modifier::new()
        .width(WIDTH)
        .material(
            glass::bar(WindowActivation::Active, WIDTH).shadow(stripe(content.urgency)),
            Corners::all(ROUNDING),
        )
        .accessible_name(content.summary.clone());
    let (id, invoking, closing) = (notification.id, actions.clone(), actions.clone());
    ui.button(
        card,
        move || invoking.notification(NotificationCommand::Invoke(id)),
        |ui| {
            let line = Modifier::new()
                .fill_max_width()
                .insets(Insets {
                    top: PADDING,
                    right: PADDING,
                    bottom: PADDING,
                    left: PADDING + STRIPE_ROOM,
                })
                .gap(PADDING)
                .align_items(Align::Start);
            ui.row(line, |ui| {
                if let Some(icon) = icon {
                    let fit = ImageFit::Contain(ImagePlacement::default());
                    ui.image(icon.clone(), Size::new(ICON, ICON), fit, Modifier::new());
                }
                ui.column(Modifier::new().weight(1.0).gap(LINE_GAP), |ui| {
                    compose_text(ui, content.summary.as_str(), &content.body);
                    let app = Modifier::new()
                        .max_lines(1)
                        .font_size(type_size::CAPTION)
                        .color(tint::MUTED);
                    ui.text(content.app_name.as_str(), app);
                });
                let close = BarButton {
                    icon: icons::close(),
                    name: "Close",
                    tint: tint::MUTED,
                    size: CLOSE,
                };
                button::compose(ui, close, Modifier::new(), move || {
                    closing.notification(NotificationCommand::Close(id));
                });
            });
        },
    );
}

fn compose_text(ui: &mut Ui, summary: &str, body: &[TextRun]) {
    let summary_text = Modifier::new()
        .max_lines(1)
        .font_size(type_size::BODY)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(tint::TEXT);
    ui.text(summary, summary_text);
    if body.is_empty() {
        return;
    }
    let (text, spans) = styled_body(body);
    let style = TextStyle {
        spans,
        ..ui.local(&TEXT_STYLE)
    };
    let body_text = Modifier::new()
        .text_style(style)
        .max_lines(BODY_LINES)
        .font_size(type_size::CAPTION)
        .color(tint::SECONDARY);
    ui.text(text, body_text);
}

fn styled_body(body: &[TextRun]) -> (String, Vec<TextSpan>) {
    let mut text = String::new();
    let mut spans = Vec::new();
    for run in body {
        let start = text.len();
        text.push_str(&run.text);
        let emphasis = run.emphasis;
        if emphasis.bold || emphasis.italic {
            spans.push(TextSpan {
                range: start..text.len(),
                weight: emphasis.bold.then_some(FontWeight::BOLD),
                italic: emphasis.italic,
                family: None,
                features: None,
            });
        }
    }
    (text, spans)
}

const fn stripe(urgency: Urgency) -> Shadow {
    match urgency {
        Urgency::Low => LOW_STRIPE,
        Urgency::Normal => NORMAL_STRIPE,
        Urgency::Critical => CRITICAL_STRIPE,
    }
}
