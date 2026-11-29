use astryx_nsh::{BannerStatus, ButtonSize, CollapsibleConfig, NodeContent, banner, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let visible = signal(true);
    let reviewed = signal(false);
    let notice_toggle = element_ref();
    let toggle_label = move || {
        if visible.get() {
            "Hide maintenance notice"
        } else {
            "Show maintenance notice"
        }
    };

    view()
        .gap(px(12.0))
        .child(
            view()
                .element_ref(&notice_toggle)
                .role(AccessibilityRole::Button)
                .label(toggle_label)
                .focusable(true)
                .self_start()
                .rounded(px(8.0))
                .border_1()
                .border_color(astryx_nsh::theme::foreground)
                .px(px(12.0))
                .py(px(8.0))
                .focus_visible(|s| s.outline(px(2.0)).outline_color(astryx_nsh::theme::focus))
                .on_press(move || visible.update(|visible| *visible = !*visible))
                .child(text(toggle_label)),
        )
        .child(when(visible, move || {
            banner("Scheduled maintenance", BannerStatus::Info)
                .description(NodeContent::from(
                    "The workspace will be read-only on Sunday from 02:00 to 04:00.",
                ))
                .is_dismissable(true)
                .collapsible(CollapsibleConfig {
                    default_is_open: Some(false),
                    ..Default::default()
                })
                .end_content(NodeContent::element(
                    button("Review schedule")
                        .size(ButtonSize::Sm)
                        .on_click(move || reviewed.set(true)),
                ))
                .on_dismiss(move || {
                    visible.set(false);
                    notice_toggle.focus();
                })
                .child(text(
                    "Running tasks will pause and resume after maintenance.",
                ))
        }))
        .child(when(reviewed, || text("Schedule reviewed")))
}
