use astryx_nsh::{
    ButtonSize, ButtonVariant, StackAlignment, StackDirection, StackWrap, button, stack,
};
use nsh_core::prelude::*;

pub fn layout_demo() -> impl IntoElement {
    let vertical = signal(false);
    let saved = signal(false);

    stack()
        .gap(3.0)
        .child(
            stack()
                .direction(move || {
                    if vertical.get() {
                        StackDirection::Vertical
                    } else {
                        StackDirection::Horizontal
                    }
                })
                .align(StackAlignment::Center)
                .gap(1.5)
                .padding(2.0)
                .padding_inline_start(3.0)
                .width(DefiniteLength::from(px(272.0)))
                .max_width(relative(1.0))
                .wrap(StackWrap::Wrap)
                .child(
                    view().child(
                        button("Change layout")
                            .size(ButtonSize::Sm)
                            .width(DefiniteLength::from(px(144.0)))
                            .on_click(move || vertical.update(|value| *value = !*value)),
                    ),
                )
                .child(
                    view().child(
                        button("Save layout")
                            .size(ButtonSize::Lg)
                            .variant(ButtonVariant::Primary)
                            .width(DefiniteLength::from(px(98.0)))
                            .on_click(move || saved.set(true)),
                    ),
                ),
        )
        .child(text(move || {
            if vertical.get() {
                "Vertical layout"
            } else {
                "Horizontal layout"
            }
        }))
        .child(text(move || {
            if saved.get() {
                "Layout saved"
            } else {
                "Layout draft"
            }
        }))
}
