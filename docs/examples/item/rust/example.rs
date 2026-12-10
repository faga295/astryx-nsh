use astryx_nsh::{
    AvatarSize, IconSize, ItemDensity, NodeContent, TextColor, avatar, badge, icon, item, stack,
    text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .gap(0.0)
            .child(
                item()
                    .start_content(Some(NodeContent::new(|| {
                        avatar().name("Alice Johnson").size(AvatarSize::Points(40.0))
                    })))
                    .label(NodeContent::from("Alice Johnson"))
                    .description(Some(NodeContent::from("Engineering Lead")))
                    .end_content(Some(NodeContent::new(|| {
                        badge().label(NodeContent::from("Admin"))
                    })))
                    .on_click_event(|_| {}),
            )
            .child(
                item()
                    .start_content(Some(NodeContent::new(|| {
                        icon("notification").size(IconSize::Sm)
                    })))
                    .label(NodeContent::from("Build completed successfully"))
                    .description(Some(NodeContent::from(
                        "Pipeline #4521 — all 42 tests passed",
                    )))
                    .end_content(Some(NodeContent::new(|| {
                        astryx_text("5h ago").color(TextColor::Secondary)
                    })))
                    .description_lines(Some(1_u32))
                    .on_click_event(|_| {}),
            )
            .child(
                item()
                    .start_content(Some(NodeContent::new(|| {
                        icon("document").size(IconSize::Sm)
                    })))
                    .label(NodeContent::from("design-spec.pdf"))
                    .description(Some(NodeContent::from("Modified 2 hours ago")))
                    .end_content(Some(NodeContent::new(|| {
                        astryx_text("2.4 MB").color(TextColor::Secondary)
                    })))
                    .is_selected(true)
                    .on_click_event(|_| {}),
            )
            .child(
                item()
                    .start_content(Some(NodeContent::new(|| {
                        icon("users").size(IconSize::Sm)
                    })))
                    .label(NodeContent::from("Compact menu item"))
                    .density(ItemDensity::Compact)
                    .on_click_event(|_| {}),
            ),
    )
}
