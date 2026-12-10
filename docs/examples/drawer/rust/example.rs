use astryx_nsh::{
    CallbackProp, CodeBlockLength, NodeContent, TextType, button, drawer, drawer_header, layout,
    layout_content,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    view()
        .p(px(24.0))
        .child(button("Open drawer").on_click(move || open.set(true)))
        .child(
            drawer()
                .is_open(open)
                .on_open_change(move |next: &bool| open.set(*next))
                .label("Details")
                .width(Some(CodeBlockLength::Points(360.0)))
                .child(
                    layout()
                        .header(Some(NodeContent::new(move || {
                            drawer_header().title("Details").on_open_change(Some(
                                CallbackProp::sync(move |next: bool| {
                                    open.set(next);
                                }),
                            ))
                        })))
                        .content(Some(NodeContent::new(|| {
                            layout_content().children(Some(NodeContent::new(|| {
                                astryx_nsh::text(
                                    "Close with Escape, the scrim, or the close button.",
                                )
                                .text_type(TextType::Body)
                            })))
                        }))),
                ),
        )
}
