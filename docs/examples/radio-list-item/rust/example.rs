use astryx_nsh::{
    BadgeVariant, IconSize, ListItemAlign, NodeContent, badge, icon, radio_list, radio_list_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let delivery = signal(SharedString::new_static("standard"));

    view().p(px(24.0)).child(
        radio_list()
            .label("Delivery speed")
            .width(Some(DefiniteLength::from(px(360.0))))
            .value(delivery)
            .on_change(move |next: &SharedString| delivery.set(next.clone()))
            .child(
                radio_list_item()
                    .label("Standard shipping")
                    .value("standard")
                    .description(Some(NodeContent::from("Arrives in 3–5 business days")))
                    .start_content(Some(NodeContent::new(|| icon("box").size(IconSize::Sm))))
                    .end_content(Some(NodeContent::new(|| {
                        badge()
                            .label(NodeContent::from("Free"))
                            .variant(BadgeVariant::Success)
                    })))
                    .align(ListItemAlign::Start),
            )
            .child(
                radio_list_item()
                    .label("Express courier")
                    .value("express")
                    .description(Some(NodeContent::from("Next-day delivery before 18:00")))
                    .start_content(Some(NodeContent::new(|| icon("rocket").size(IconSize::Sm))))
                    .end_content(Some(NodeContent::new(|| {
                        badge()
                            .label(NodeContent::from("$12"))
                            .variant(BadgeVariant::Neutral)
                    })))
                    .align(ListItemAlign::Start),
            )
            .child(
                radio_list_item()
                    .label("Same-day pickup")
                    .value("pickup")
                    .description(Some(NodeContent::from("Unavailable for this warehouse")))
                    .start_content(Some(NodeContent::new(|| icon("clock").size(IconSize::Sm))))
                    .is_disabled(true)
                    .align(ListItemAlign::Start),
            ),
    )
}
