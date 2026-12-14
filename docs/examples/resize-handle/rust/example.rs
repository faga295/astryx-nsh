use astryx_nsh::{
    ButtonSize, CardVariant, CodeBlockLength, LayoutHeight, NodeContent, TextColor,
    UseResizableOptions, button, card, heading, layout, layout_content, layout_panel,
    resize_handle, text as astryx_text, use_resizable, v_stack,
};
use nsh_core::{geometry::Axis, prelude::*};

pub fn scene() -> impl IntoElement {
    let sidebar = use_resizable(
        UseResizableOptions::new(240.0)
            .min_size(160.0)
            .max_size(360.0)
            .collapsible(true)
            .snaps(vec![200.0, 280.0]),
    );

    view().p(px(24.0)).child(
        card()
            .variant(CardVariant::Muted)
            .height(Some(CodeBlockLength::Points(280.0)))
            .width(Some(CodeBlockLength::Points(600.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .start(Some(NodeContent::List(vec![
                        NodeContent::new(move || {
                            layout_panel()
                                .resizable(move || Some(sidebar.controller()))
                                .has_divider(false)
                                .children(Some(NodeContent::new(move || {
                                    v_stack()
                                        .gap(2.0)
                                        .child(heading(4, "Sidebar"))
                                        .child(
                                            astryx_text(move || {
                                                format!("{}px wide", sidebar.size().round() as i32)
                                            })
                                            .color(TextColor::Secondary),
                                        )
                                })))
                        }),
                        NodeContent::new(move || {
                            resize_handle("Resize sidebar")
                                .direction(Some(Axis::Horizontal))
                                .has_divider(true)
                                .resizable(move || Some(sidebar.controller()))
                        }),
                    ])))
                    .content(Some(NodeContent::new(move || {
                        layout_content().children(Some(NodeContent::new(move || {
                            v_stack()
                                .gap(2.0)
                                .child(heading(4, "Content"))
                                .child(
                                    astryx_text("Drag the handle to resize the sidebar.")
                                        .color(TextColor::Secondary),
                                )
                                .child(when(
                                    move || sidebar.is_collapsed(),
                                    move || {
                                        button("Expand sidebar")
                                            .size(ButtonSize::Sm)
                                            .on_click(move || sidebar.expand())
                                    },
                                ))
                        })))
                    })))
            }))),
    )
}
