use astryx_nsh::{
    ButtonSize, ButtonVariant, StackCrossAlignment, StackDirection, StackItemSize, StackWrap, button, stack,
    stack_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let vertical = signal(false);
    let saved = signal(false);

    stack()
        .tag(nsh_core::WebElement::Section)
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
                .align(StackCrossAlignment::Center)
                .gap(1.5)
                .padding(2.0)
                .padding_inline_start(3.0)
                .width(DefiniteLength::from(px(272.0)))
                .max_width(relative(1.0))
                .wrap(StackWrap::Wrap)
                .child(
                    stack_item()
                        .child(
                            button("Change layout")
                                .size(ButtonSize::Sm)
                                .width(DefiniteLength::from(px(144.0)))
                                .on_click(move || vertical.update(|value| *value = !*value)),
                        ),
                )
                .child(
                    stack_item()
                        .child(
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
        .child(
            stack()
                .height(DefiniteLength::from(px(42.)))
                .is_scrollable(true)
                .child(view().h(px(64.)).flex_shrink_0().child(text("Stack viewport start")))
                .child(text("Stack viewport end")),
        )
        .child(
            stack()
                .height(DefiniteLength::from(px(42.)))
                .child(
                    stack_item()
                        .size(StackItemSize::Fill)
                        .is_scrollable(true)
                        .child(view().h(px(64.)).flex_shrink_0().child(text("Item viewport start")))
                        .child(text("Item viewport end")),
                ),
        )
}
