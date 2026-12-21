use gpui::{div, prelude::*, px, Div, FontWeight, SharedString, Stateful};

use crate::theme::*;

pub fn primary_button(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id.into())
        .px(px(24.))
        .py(px(12.))
        .rounded(RADIUS_BUTTON)
        .bg(flame())
        .text_color(paper())
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(TEXT_BODY)
        .shadow(shadow_sm())
        .cursor_pointer()
        .hover(|s| s.bg(flame_hover()))
        .child(label.into())
}

pub fn secondary_button(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id.into())
        .px(px(20.))
        .py(px(11.))
        .rounded(RADIUS_BUTTON)
        .bg(paper())
        .border_1()
        .border_color(bone())
        .text_color(ink())
        .font_weight(FontWeight::MEDIUM)
        .text_size(TEXT_BODY)
        .cursor_pointer()
        .hover(|s| s.border_color(flame()).text_color(flame()))
        .child(label.into())
}

pub fn text_link(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id.into())
        .text_color(flame())
        .font_weight(FontWeight::MEDIUM)
        .text_size(TEXT_BODY)
        .cursor_pointer()
        .hover(|s| s.underline())
        .child(label.into())
}

pub fn pill(id: impl Into<SharedString>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    let base = div()
        .id(id.into())
        .px(px(14.))
        .py(px(7.))
        .rounded(RADIUS_PILL)
        .text_size(TEXT_CAPTION)
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .child(label.into());
    if selected {
        base.bg(ink()).text_color(paper())
    } else {
        base.bg(paper())
            .border_1()
            .border_color(mist())
            .text_color(stone())
            .hover(|s| s.border_color(flame()).text_color(ink()))
    }
}

pub fn card() -> Div {
    div()
        .bg(paper())
        .rounded(RADIUS_CARD)
        .shadow(shadow_card())
        .p(px(32.))
}

pub fn eyebrow(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(TEXT_CAPTION)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(flame())
        .child(text.into().to_uppercase())
}

pub fn page_title(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(FONT_DISPLAY)
        .text_size(TEXT_DISPLAY)
        .line_height(px(54.))
        .text_color(ink())
        .child(text.into())
}

pub fn label(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(TEXT_CAPTION)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(stone())
        .child(text.into())
}

pub fn muted(text: impl Into<SharedString>) -> Div {
    div().text_size(TEXT_BODY).text_color(stone()).child(text.into())
}

/// `- value +` control. The caller handles clicks on the returned ids `{id}-dec` and `{id}-inc`.
pub fn stepper(
    id: &str,
    value: String,
    on_dec: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    on_inc: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Div {
    let round = |id: String, glyph: &'static str| {
        div()
            .id(SharedString::from(id))
            .size(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(RADIUS_PILL)
            .border_1()
            .border_color(bone())
            .bg(paper())
            .text_color(ink())
            .text_size(TEXT_SUBHEADING)
            .cursor_pointer()
            .hover(|s| s.border_color(flame()).text_color(flame()))
            .child(glyph)
    };
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(round(format!("{id}-dec"), "−").on_click(on_dec))
        .child(
            div()
                .min_w(px(72.))
                .flex()
                .justify_center()
                .text_size(TEXT_SUBHEADING)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink())
                .child(value),
        )
        .child(round(format!("{id}-inc"), "+").on_click(on_inc))
}
