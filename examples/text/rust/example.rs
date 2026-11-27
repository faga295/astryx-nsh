use astryx_nsh::{TextAs, TextDisplay, TextTruncateTooltip, TextType, TextWeight, button, text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let expanded = signal(false);
    let bold_total = signal(false);
    view()
        .gap(px(12.0))
        .child(text("Workspace activity").text_as(TextAs::H2).text_type(TextType::Display3))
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
        .child(
            view().w(px(240.0))
                .child(text("Inline").test_id("inline"))
                .child(text("Block").display(TextDisplay::Block).test_id("block"))
                .child(
                    text("Nested ").text_type(TextType::Supporting).test_id("rich")
                        .child(text("emphasis").text_type(TextType::Inherit)
                            .weight(Some(TextWeight::Bold)).test_id("rich-emphasis")),
                )
                .child(text("First line\nSecond line\nThird line")
                    .max_lines(2_u32).has_capsize(true)
                    .has_truncate_tooltip(TextTruncateTooltip::Disabled).test_id("capsize"))
                .child(text("First line\nSecond line\nThird line")
                    .max_lines(2_u32)
                    .has_truncate_tooltip(TextTruncateTooltip::Disabled).test_id("two-lines")),
        )
}
