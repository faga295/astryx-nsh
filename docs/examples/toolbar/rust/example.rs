use astryx_nsh::{
    ButtonVariant, CodeBlockLength, NodeContent, SectionEdge, ToastOptions, button, card, heading,
    icon, section, toast_viewport, toolbar, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn ToolbarDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        card()
            .width(Some(CodeBlockLength::Points(600.)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::List(vec![
                NodeContent::new(move || {
                    toolbar()
                        .label("Document toolbar")
                        .dividers(vec![SectionEdge::Bottom])
                        .start_content(Some(NodeContent::new(move || {
                            button("Back")
                                .variant(ButtonVariant::Ghost)
                                .icon(Some(NodeContent::new(|| icon("chevronLeft"))))
                                .is_icon_only(true)
                                .on_click(move || {
                                    let _ = show_toast.show(ToastOptions::new(
                                        "Demo: the previous page would open here",
                                    ));
                                })
                        })))
                        .center_content(Some(NodeContent::new(|| heading(4, "Title"))))
                        .end_content(Some(NodeContent::List(vec![
                            NodeContent::new(move || {
                                button("Discard")
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(move || {
                                        let _ = show_toast.show(ToastOptions::new(
                                            "Demo: your changes would be discarded here",
                                        ));
                                    })
                            }),
                            NodeContent::new(move || {
                                button("Save")
                                    .variant(ButtonVariant::Primary)
                                    .on_click(move || {
                                        let _ = show_toast.show(ToastOptions::new(
                                            "Demo: your changes would be saved here",
                                        ));
                                    })
                            }),
                        ])))
                }),
                NodeContent::new(section),
            ]))),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(toolbar_demo())
}
