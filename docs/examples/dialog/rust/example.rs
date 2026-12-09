use astryx_nsh::{CallbackProp, NodeContent, TextType, button, dialog, dialog_header};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    view()
        .p(px(24.0))
        .child(button("Open dialog").on_click(move || open.set(true)))
        .child(
            dialog("")
                .is_open(move || Some(open.get()))
                .on_open_change(move |next: &bool| open.set(*next))
                .width(DefiniteLength::from(px(400.0)))
                .child(
                    dialog_header()
                        .title(Some(NodeContent::from("Dialog Title")))
                        .on_open_change(Some(CallbackProp::sync(move |next: bool| {
                            open.set(next);
                        }))),
                )
                .child(
                    astryx_nsh::text(
                        "Are you sure you want to proceed? This action can be undone later from settings.",
                    )
                    .text_type(TextType::Body),
                ),
        )
}
