use astryx_nsh::{
    CallbackProp, NodeContent, TextType, dialog, dialog_header, layout, layout_content,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        dialog("")
            .is_open(Some(true))
            .is_inline(true)
            .on_open_change(|_: &bool| {})
            .child(
                layout()
                    .header(Some(NodeContent::new(|| {
                        dialog_header()
                            .title(Some(NodeContent::from("Modal Title")))
                            .on_open_change(Some(CallbackProp::sync(|_: bool| {})))
                    })))
                    .content(Some(NodeContent::new(|| {
                        layout_content().children(Some(NodeContent::new(|| {
                            astryx_nsh::text("Dialog content goes here.").text_type(TextType::Body)
                        })))
                    }))),
            ),
    )
}
