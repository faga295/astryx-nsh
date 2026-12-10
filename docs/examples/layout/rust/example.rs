use astryx_nsh::{
    BadgeVariant, ButtonVariant, CodeBlockLength, LayoutHeight, NodeContent, SpacingStep,
    StackCrossAlignment, StackMainAlignment, TextColor, TextType, ToastOptions, badge, button,
    h_stack, heading, layout, layout_content, layout_footer, layout_header, layout_panel, list,
    list_item, section, text as astryx_text, toast_viewport, use_toast, v_stack,
};
use nsh_core::prelude::*;

#[component]
fn LayoutDemo() -> impl IntoElement {
    let show_toast = use_toast();
    view().p(px(24.)).child(
        section()
            .padding(Some(SpacingStep::from(4.)))
            .height(Some(CodeBlockLength::Points(320.)))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .header(Some(NodeContent::new(|| {
                        layout_header()
                            .has_divider(Some(true))
                            .children(Some(NodeContent::new(|| {
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .child(heading(4, "Projects"))
                                    .child(
                                        badge()
                                            .variant(BadgeVariant::Info)
                                            .label(NodeContent::from("3 active")),
                                    )
                            })))
                    })))
                    .start(Some(NodeContent::new(|| {
                        layout_panel()
                            .has_divider(true)
                            .width(Some(CodeBlockLength::Points(140.)))
                            .children(Some(NodeContent::new(|| {
                                list()
                                    .child(list_item("Dashboard").is_selected(Some(true)))
                                    .child(list_item("Analytics"))
                                    .child(list_item("Settings"))
                            })))
                    })))
                    .content(Some(NodeContent::new(|| {
                        layout_content().children(Some(NodeContent::new(|| {
                            v_stack()
                                .gap(2.0)
                                .child(heading(5, "Welcome back"))
                                .child(
                                    astryx_text(
                                        "You have 3 active projects and 2 pending reviews.",
                                    )
                                    .text_type(TextType::Body)
                                    .color(TextColor::Secondary),
                                )
                        })))
                    })))
                    .footer(Some(NodeContent::new(move || {
                        layout_footer()
                            .has_divider(Some(true))
                            .children(Some(NodeContent::new(move || {
                                h_stack().gap(2.0).h_align(Some(StackMainAlignment::End)).child(
                                    button("New Project")
                                        .variant(ButtonVariant::Primary)
                                        .on_click(move || {
                                            let _ = show_toast.show(ToastOptions::new(
                                                "Demo: a new project would be created here",
                                            ));
                                        }),
                                )
                            })))
                    })))
            }))),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(layout_demo())
}
