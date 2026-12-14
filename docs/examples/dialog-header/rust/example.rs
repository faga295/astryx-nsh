use astryx_nsh::{
    CallbackProp, IconColor, NodeContent, TextType, button, dialog, dialog_header, icon, layout,
    layout_content, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(true);

    view().p(px(24.0)).child(dynamic(move || {
        if open.get() {
            dialog("")
                .is_open(Some(true))
                .is_inline(true)
                .on_open_change(move |next: &bool| open.set(*next))
                .child(
                    layout()
                        .header(Some(NodeContent::new(move || {
                            dialog_header()
                                .title(Some(NodeContent::from("Publish release")))
                                .subtitle(Some(NodeContent::from(
                                    "Review target environments before deploying.",
                                )))
                                .start_content(Some(NodeContent::new(|| {
                                    icon("rocket").color(IconColor::Accent)
                                })))
                                .has_divider(true)
                                .on_open_change(Some(CallbackProp::sync(move |next: bool| {
                                    open.set(next);
                                })))
                        })))
                        .content(Some(NodeContent::new(|| {
                            layout_content().children(Some(NodeContent::new(|| {
                                text(
                                    "All checks passed. Ready to deploy version 2.4.0 to production.",
                                )
                                .text_type(TextType::Body)
                            })))
                        }))),
                )
                .into_element()
        } else {
            button("Reopen dialog")
                .on_click(move || open.set(true))
                .into_element()
        }
    }))
}
