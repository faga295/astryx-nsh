use astryx_nsh::{
    BadgeVariant, CallbackProp, IconSize, ItemDensity, ItemLayout, NodeContent, badge, icon, item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("search");

    view()
        .w(px(384.))
        .gap(px(8.))
        .child(
            item()
                .start_content(Some(NodeContent::new(|| icon("search").size(IconSize::Sm))))
                .label(NodeContent::from("Search index"))
                .description(Some(NodeContent::from("Updated 2 minutes ago")))
                .end_content(Some(NodeContent::new(|| {
                    badge().variant(BadgeVariant::Success).label("Active")
                })))
                .is_selected(move || selected.get() == "search")
                .on_click(CallbackProp::sync(move |()| selected.set("search"))),
        )
        .child(
            item()
                .start_content(Some(NodeContent::new(|| icon("clock").size(IconSize::Sm))))
                .label(NodeContent::from("Scheduled backups"))
                .description(Some(NodeContent::from("Runs nightly at 02:00 UTC")))
                .end_content(Some(NodeContent::new(|| badge().label("Daily"))))
                .is_selected(move || selected.get() == "backups")
                .on_click(CallbackProp::sync(move |()| selected.set("backups"))),
        )
        .child(
            item()
                .start_content(Some(NodeContent::new(|| icon("wrench").size(IconSize::Sm))))
                .label(NodeContent::from("Inline status row"))
                .description(Some(NodeContent::from("Compact single-line layout")))
                .layout(ItemLayout::Inline)
                .density(ItemDensity::Compact)
                .is_selected(move || selected.get() == "inline")
                .on_click(CallbackProp::sync(move |()| selected.set("inline"))),
        )
        .child(
            item()
                .start_content(Some(NodeContent::new(|| icon("info").size(IconSize::Sm))))
                .label(NodeContent::from("Legacy webhooks"))
                .description(Some(NodeContent::from("Disabled in this workspace")))
                .is_disabled(true)
                .on_click(CallbackProp::sync(move |()| selected.set("webhooks"))),
        )
        .child(text(move || format!("Active row: {}", selected.get())))
}
