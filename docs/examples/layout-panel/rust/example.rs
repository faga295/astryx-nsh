use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, CodeBlockLength, LayoutHeight, NodeContent,
    SpacingStep, TextColor, TextType, badge, button, heading, layout, layout_content, layout_panel,
    list, list_item, section, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::new_static("overview"));
    let wide = signal(false);

    view().p(px(24.0)).child(
        section()
            .padding(Some(SpacingStep::from(4.0)))
            .height(Some(CodeBlockLength::Points(280.0)))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .start(Some(NodeContent::new(move || {
                        layout_panel()
                            .width(Some(CodeBlockLength::Points(150.0)))
                            .has_divider(true)
                            .padding(Some(SpacingStep::from(3.0)))
                            .label("Navigation")
                            .children(Some(NodeContent::new(move || {
                                list()
                                    .child(
                                        list_item("Overview")
                                            .is_selected(move || {
                                                Some(selected.get().as_ref() == "overview")
                                            })
                                            .on_click_event(move |_| {
                                                selected.set(SharedString::new_static("overview"))
                                            }),
                                    )
                                    .child(
                                        list_item("Releases")
                                            .is_selected(move || {
                                                Some(selected.get().as_ref() == "releases")
                                            })
                                            .on_click_event(move |_| {
                                                selected.set(SharedString::new_static("releases"))
                                            }),
                                    )
                                    .child(
                                        list_item("Members")
                                            .is_selected(move || {
                                                Some(selected.get().as_ref() == "members")
                                            })
                                            .on_click_event(move |_| {
                                                selected.set(SharedString::new_static("members"))
                                            }),
                                    )
                            })))
                    })))
                    .content(Some(NodeContent::new(move || {
                        layout_content()
                            .padding(Some(SpacingStep::from(4.0)))
                            .children(Some(NodeContent::new(move || {
                                v_stack()
                                    .gap(2.0)
                                    .child(heading(
                                        4,
                                        move || match selected.get().as_ref() {
                                            "releases" => NodeContent::from("Releases"),
                                            "members" => NodeContent::from("Members"),
                                            _ => NodeContent::from("Overview"),
                                        },
                                    ))
                                    .child(
                                        astryx_text(move || match selected.get().as_ref() {
                                            "releases" => {
                                                "Track upcoming releases and inspect deployment readiness in the side panel."
                                            }
                                            "members" => {
                                                "Review team roles and pending invitations without leaving the workspace."
                                            }
                                            _ => {
                                                "Logical start and end LayoutPanel regions frame the center content."
                                            }
                                        })
                                        .text_type(TextType::Body)
                                        .color(TextColor::Secondary),
                                    )
                            })))
                    })))
                    .end(Some(NodeContent::new(move || {
                        layout_panel()
                            .width(move || {
                                Some(CodeBlockLength::Points(if wide.get() {
                                    200.0
                                } else {
                                    150.0
                                }))
                            })
                            .has_divider(true)
                            .padding(Some(SpacingStep::from(3.0)))
                            .label("Details")
                            .children(Some(NodeContent::new(move || {
                                v_stack()
                                    .gap(3.0)
                                    .child(heading(5, "Inspector"))
                                    .child(
                                        badge().variant(BadgeVariant::Info).label(move || {
                                            match selected.get().as_ref() {
                                                "releases" => NodeContent::from("v2.4"),
                                                "members" => NodeContent::from("12 members"),
                                                _ => NodeContent::from("3 active"),
                                            }
                                        }),
                                    )
                                    .child(
                                        astryx_text(move || {
                                            if wide.get() {
                                                "Width: 200px"
                                            } else {
                                                "Width: 150px"
                                            }
                                        })
                                        .text_type(TextType::Supporting)
                                        .color(TextColor::Secondary),
                                    )
                                    .child(
                                        button(move || {
                                            if wide.get() { "Compact" } else { "Wider" }
                                        })
                                        .size(Some(ButtonSize::Sm))
                                        .variant(ButtonVariant::Secondary)
                                        .on_click(move || wide.set(!wide.get_untracked())),
                                    )
                            })))
                    })))
            }))),
    )
}
