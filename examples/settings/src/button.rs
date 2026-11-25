use astryx_nsh::{ButtonVariant, button};
use nsh_core::prelude::*;

pub fn counter() -> impl IntoElement {
    let count = signal(0_u32);
    view()
        .child(
            button("Add")
                .variant(ButtonVariant::Primary)
                .on_click(move || count.update(|n| *n += 1)),
        )
        .child(text(move || format!("Count: {}", count.get())))
}
