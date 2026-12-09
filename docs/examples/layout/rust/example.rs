use astryx_nsh::{
    NodeContent, TextColor, TextType, heading, layout, layout_content, layout_footer,
    layout_header, text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().h(px(320.)).p(px(24.)).child(
        layout()
            .header(Some(NodeContent::new(|| {
                layout_header().children(Some(NodeContent::new(|| heading(3, "Page Title"))))
            })))
            .content(Some(NodeContent::new(|| {
                layout_content().children(Some(NodeContent::new(|| {
                    astryx_text(
                        "Main content area. This is the scrollable center section of the layout.",
                    )
                    .text_type(TextType::Body)
                    .color(Some(TextColor::Secondary))
                })))
            })))
            .footer(Some(NodeContent::new(|| {
                layout_footer().children(Some(NodeContent::new(|| {
                    astryx_text("Footer: status bar or actions")
                        .text_type(TextType::Supporting)
                        .color(Some(TextColor::Secondary))
                })))
            }))),
    )
}
