use astryx_nsh::{
    BadgeVariant, CodeBlockLength, IconSize, ListItemAlign, NodeContent, StackDirection, TextColor,
    TextType, badge, card, icon, list, list_item, stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::new_static("notifications"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(420.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        list()
                            .header("Workspace settings")
                            .has_dividers(true)
                            .child(
                                list_item("Notifications")
                                    .description("Email, desktop, and digest preferences")
                                    .start_content(Some(NodeContent::new(|| {
                                        icon("notification").size(IconSize::Sm)
                                    })))
                                    .end_content(Some(NodeContent::new(|| {
                                        badge().label("3").variant(BadgeVariant::Info)
                                    })))
                                    .is_selected(move || {
                                        Some(selected.get().as_ref() == "notifications")
                                    })
                                    .on_click_event(move |_| {
                                        selected.set(SharedString::new_static("notifications"));
                                    }),
                            )
                            .child(
                                list_item("Security")
                                    .description("Password, passkeys, and active sessions")
                                    .start_content(Some(NodeContent::new(|| {
                                        icon("shield").size(IconSize::Sm)
                                    })))
                                    .end_content(Some(NodeContent::new(|| {
                                        badge().label("Active").variant(BadgeVariant::Success)
                                    })))
                                    .is_selected(move || Some(selected.get().as_ref() == "security"))
                                    .on_click_event(move |_| {
                                        selected.set(SharedString::new_static("security"));
                                    }),
                            )
                            .child(
                                list_item("Members")
                                    .description("Invite teammates and manage workspace roles")
                                    .align(ListItemAlign::FirstLine)
                                    .start_content(Some(NodeContent::new(|| {
                                        icon("users").size(IconSize::Sm)
                                    })))
                                    .end_content(Some(NodeContent::new(|| {
                                        icon("chevronRight").size(IconSize::Sm)
                                    })))
                                    .is_selected(move || Some(selected.get().as_ref() == "members"))
                                    .on_click_event(move |_| {
                                        selected.set(SharedString::new_static("members"));
                                    }),
                            )
                            .child(
                                list_item("Billing export")
                                    .description("Requires organization owner permissions")
                                    .start_content(Some(NodeContent::new(|| {
                                        icon("document").size(IconSize::Sm)
                                    })))
                                    .is_disabled(Some(true))
                                    .on_click_event(move |_| {
                                        selected.set(SharedString::new_static("billing"));
                                    }),
                            )
                    }))),
            )
            .child(
                text(move || SharedString::from(format!("Selected section: {}", selected.get())))
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary)),
            ),
    )
}
