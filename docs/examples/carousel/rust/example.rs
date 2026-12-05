use astryx_nsh::{card, carousel};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(360.)).child(
        carousel()
            .label(Some("Featured templates".into()))
            .has_loop(true)
            .child(card().w(px(150.)).child(text("Template 1")))
            .child(card().w(px(150.)).child(text("Template 2")))
            .child(card().w(px(150.)).child(text("Template 3"))),
    )
}
