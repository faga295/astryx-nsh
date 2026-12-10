use astryx_nsh::{NodeContent, StackDirection, TextType, code, stack, text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(3.0)
            .child(
                text("")
                    .text_type(TextType::Body)
                    .children(NodeContent::List(vec![
                        NodeContent::from("Run "),
                        NodeContent::element(code("npm install @astryxdesign/core")),
                        NodeContent::from(" to add the package."),
                    ])),
            )
            .child(
                text("")
                    .text_type(TextType::Body)
                    .children(NodeContent::List(vec![
                        NodeContent::from("Use the "),
                        NodeContent::element(code("variant")),
                        NodeContent::from(" prop to switch between "),
                        NodeContent::element(code("primary")),
                        NodeContent::from(", "),
                        NodeContent::element(code("secondary")),
                        NodeContent::from(", and "),
                        NodeContent::element(code("ghost")),
                        NodeContent::from(" styles."),
                    ])),
            ),
    )
}
