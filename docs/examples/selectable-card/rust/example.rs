use astryx_nsh::{NodeContent, TextType, heading, selectable_card, text, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_selected = signal(true);
    view().p(px(24.0)).child(
        selectable_card()
            .label("Pro plan")
            .is_selected(is_selected)
            .padding(4.)
            .on_change(move |next: &bool| is_selected.set(*next))
            .children(Some(NodeContent::element(
                v_stack()
                    .gap(1.)
                    .child(heading(3, "Pro plan"))
                    .child(
                        text("$29/month, unlimited projects and priority support.")
                            .text_type(TextType::Body),
                    ),
            ))),
    )
}
