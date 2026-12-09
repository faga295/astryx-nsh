use astryx_nsh::{CardVariant, NodeContent, TextType, card, center};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        view().self_start().child(
            card()
                .variant(CardVariant::Muted)
                .padding(0.)
                .children(Some(NodeContent::new(|| {
                    center()
                        .width(DefiniteLength::from(px(240.)))
                        .height(DefiniteLength::from(px(120.)))
                        .child(astryx_nsh::text("Centered content").text_type(TextType::Body))
                }))),
        ),
    )
}
