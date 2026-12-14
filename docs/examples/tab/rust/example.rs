use astryx_nsh::{
    BadgeVariant, IconSize, NodeContent, StackDirection, TextColor, badge, icon, stack, tab,
    tab_list, tab_panel, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::new_static("overview"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                tab_list()
                    .value(move || value.get())
                    .on_change(move |next: &SharedString| value.set(next.clone()))
                    .role(Some(AccessibilityRole::Tablist))
                    .has_divider(true)
                    .accessibility_label(Some(SharedString::from("Project views")))
                    .child(
                        tab()
                            .value("overview")
                            .label("Overview")
                            .panel_id(Some(SharedString::from("panel-overview")))
                            .icon(Some(NodeContent::new(|| icon("home").size(IconSize::Sm)))),
                    )
                    .child(
                        tab()
                            .value("saved")
                            .label("Saved")
                            .panel_id(Some(SharedString::from("panel-saved")))
                            .icon(Some(NodeContent::new(|| {
                                icon("bookmark").size(IconSize::Sm)
                            })))
                            .selected_icon(Some(NodeContent::new(|| {
                                icon("bookmarkFilled").size(IconSize::Sm)
                            })))
                            .end_content(Some(NodeContent::new(|| {
                                badge().label("3").variant(BadgeVariant::Info)
                            }))),
                    )
                    .child(
                        tab()
                            .value("settings")
                            .label("Settings")
                            .panel_id(Some(SharedString::from("panel-settings")))
                            .icon(Some(NodeContent::new(|| {
                                icon("settings").size(IconSize::Sm)
                            })))
                            .is_label_hidden(true),
                    )
                    .child(tab().value("archived").label("Archived").is_disabled(true)),
            )
            .child(dynamic(move || match value.get().as_ref() {
                "saved" => tab_panel()
                    .id("panel-saved")
                    .accessibility_label(Some(SharedString::from("Saved")))
                    .children(NodeContent::new(|| {
                        text("3 saved items pinned for quick access.")
                            .color(Some(TextColor::Secondary))
                    })),
                "settings" => tab_panel()
                    .id("panel-settings")
                    .accessibility_label(Some(SharedString::from("Settings")))
                    .children(NodeContent::new(|| {
                        text("Icon-only tabs keep their label as an accessible name.")
                            .color(Some(TextColor::Secondary))
                    })),
                _ => tab_panel()
                    .id("panel-overview")
                    .accessibility_label(Some(SharedString::from("Overview")))
                    .children(NodeContent::new(|| {
                        text("Overview shows recent deployments and workspace activity.")
                            .color(Some(TextColor::Secondary))
                    })),
            })),
    )
}
