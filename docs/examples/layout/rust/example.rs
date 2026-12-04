use astryx_nsh::{
    LayoutHeight, NodeContent, layout, layout_content, layout_footer, layout_header, layout_panel,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        layout()
            .height(LayoutHeight::Auto)
            .default_has_dividers(true)
            .header(Some(NodeContent::new(|| {
                layout_header().children(Some("Workspace".into()))
            })))
            .start(Some(NodeContent::new(|| {
                layout_panel()
                    .width(Some(astryx_nsh::CodeBlockLength::Points(92.)))
                    .children(Some("Folders".into()))
            })))
            .footer(Some(NodeContent::new(|| {
                layout_footer().children(Some("Ready".into()))
            })))
            .children(Some(NodeContent::new(|| {
                layout_content()
                    .is_scrollable(false)
                    .children(Some("Document".into()))
            }))),
    )
}
