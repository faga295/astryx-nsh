use astryx_nsh::{CodeBlockLength, GridColumns, SpacingStep, card, grid};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mut demo = grid()
        .columns(GridColumns::Fixed(3))
        .gap(SpacingStep::from(2.))
        .width(Some(CodeBlockLength::Points(400.)))
        .max_width(Some(CodeBlockLength::Css("100%".into())));
    for i in 1..=12 {
        demo = demo.child(card().children(Some(format!("Item {i}").into())));
    }
    view().p(px(24.)).child(demo)
}
