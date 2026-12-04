use astryx_nsh::{
    GridColumns, GridSpanColumns, ResponsiveColumns, SpacingStep, card, grid, grid_span,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        grid()
            .columns(GridColumns::Responsive(ResponsiveColumns {
                min_width: 80.,
                max: Some(3),
                repeat: None,
            }))
            .gap(SpacingStep::from(2.))
            .row_height(Some(36.))
            .child(card().children(Some("One".into())))
            .child(card().children(Some("Two".into())))
            .child(
                grid_span()
                    .columns(Some(GridSpanColumns::Full))
                    .children(Some("Summary".into())),
            ),
    )
}
