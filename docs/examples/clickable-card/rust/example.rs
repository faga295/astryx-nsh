use astryx_nsh::{NodeContent, TextType, clickable_card, heading, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        clickable_card()
            .label("View product details")
            .href("#")
            .padding(4.0)
            .children(Some(NodeContent::element(
                v_stack()
                    .gap(1.0)
                    .child(heading(3, "Wireless Headphones"))
                    .child(
                        astryx_nsh::text(
                            "Noise-cancelling over-ear headphones with 30-hour battery life.",
                        )
                        .text_type(TextType::Body),
                    ),
            ))),
    )
}
