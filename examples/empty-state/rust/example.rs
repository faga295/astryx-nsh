use astryx_nsh::{ButtonVariant, NodeContent, button, empty_state};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let filtered = signal(true);
    empty_state(move || {
        if filtered.get() {
            "No matching projects"
        } else {
            "还没有项目"
        }
    })
    .description(move || {
        let description = if filtered.get() {
            "Clear the filters to see all projects."
        } else {
            "创建项目后，它会显示在这里。"
        };
        Some(description.into())
    })
    .heading_level(2)
    .is_compact(move || !filtered.get())
    .icon(NodeContent::element(
        text("⌕")
            .text_2xl()
            .role(AccessibilityRole::Image)
            .label("Search illustration"),
    ))
    .actions(NodeContent::element(dynamic(move || {
        [
            button(move || {
                if filtered.get() {
                    "Clear filters"
                } else {
                    "清除筛选"
                }
            })
            .variant(ButtonVariant::Primary)
            .on_click(move || filtered.set(false)),
            button(move || {
                if filtered.get() {
                    "Restore filters"
                } else {
                    "恢复筛选"
                }
            })
            .on_click(move || filtered.set(true)),
        ]
    })))
}
