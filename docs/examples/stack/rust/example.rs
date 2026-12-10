use astryx_nsh::{
    StackCrossAlignment, StackMainAlignment, StackWrap, h_stack, token, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        h_stack()
            .gap(10.0)
            .h_align(Some(StackMainAlignment::Center))
            .wrap(StackWrap::Wrap)
            .child(
                h_stack()
                    .gap(2.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(token().label("Horizontal"))
                    .child(token().label("Horizontal"))
                    .child(token().label("Horizontal")),
            )
            .child(
                v_stack()
                    .gap(2.0)
                    .child(token().label("Vertical"))
                    .child(token().label("Vertical"))
                    .child(token().label("Vertical")),
            ),
    )
}
