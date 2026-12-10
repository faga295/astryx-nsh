use astryx_nsh::{TextType, dialog, heading, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        dialog("")
            .is_open(Some(true))
            .is_inline(true)
            .width(DefiniteLength::from(px(400.0)))
            .child(
                v_stack()
                    .gap(2.0)
                    .child(heading(3, "Dialog Title"))
                    .child(
                        astryx_nsh::text(
                            "Are you sure you want to proceed? This action can be undone later from settings.",
                        )
                        .text_type(TextType::Body),
                    ),
            ),
    )
}
