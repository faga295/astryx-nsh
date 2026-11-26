use astryx_nsh::{TextType, TextWeight, button, text};
use nsh_core::prelude::*;

pub fn preview() -> impl IntoElement {
    let expanded = signal(false);
    let bold_total = signal(false);
    view()
        .gap(px(12.0))
        .child(text("Workspace activity").text_type(TextType::Display3))
        .child(text("Session summary").text_type(TextType::Supporting))
        .child(
            button(move || {
                if expanded.get() {
                    "Show fewer lines"
                } else {
                    "Show all lines"
                }
            })
            .on_click(move || expanded.update(|value| *value = !*value)),
        )
        .child(
            view().w(px(240.0)).max_w(relative(1.0)).child(
                text("The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。")
                    .test_id("summary")
                    .max_lines(move || if expanded.get() { 0_u32 } else { 1 }),
            ),
        )
        .child(
            button("Toggle bold total")
                .on_click(move || bold_total.update(|value| *value = !*value)),
        )
        .child(
            text("12 / 24")
                .text_type(TextType::Code)
                .weight(move || {
                    Some(if bold_total.get() {
                        TextWeight::Bold
                    } else {
                        TextWeight::Normal
                    })
                })
                .has_tabular_numbers(true),
        )
}
