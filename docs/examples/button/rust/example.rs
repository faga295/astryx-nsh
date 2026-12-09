use astryx_nsh::{ButtonVariant, TextColor, TextSize, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let clicks = signal(0_u32);

    view()
        .gap(px(12.))
        .p(px(24.))
        .child(
            button("Click me")
                .variant(ButtonVariant::Primary)
                .on_click(move || clicks.update(|n| *n += 1)),
        )
        .child(when(
            move || clicks.get() > 0,
            move || {
                astryx_nsh::text(move || {
                    let count = clicks.get();
                    let unit = if count == 1 { "time" } else { "times" };
                    format!("Clicked {count} {unit}")
                })
                .size(TextSize::Small)
                .color(TextColor::Secondary)
            },
        ))
}
