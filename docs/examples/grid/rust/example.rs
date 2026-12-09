use astryx_nsh::{GridColumns, SpacingStep, card, grid};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        grid()
            .columns(GridColumns::Fixed(3))
            .gap(SpacingStep::from(2.))
            .child(
                card()
                    .padding(Some(SpacingStep::from(4.)))
                    .children(Some("Item 1".into())),
            )
            .child(
                card()
                    .padding(Some(SpacingStep::from(4.)))
                    .children(Some("Item 2".into())),
            )
            .child(
                card()
                    .padding(Some(SpacingStep::from(4.)))
                    .children(Some("Item 3".into())),
            ),
    )
}
