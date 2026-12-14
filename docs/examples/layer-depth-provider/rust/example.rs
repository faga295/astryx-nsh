use astryx_nsh::{
    LayerPlacement, NodeContent, SpacingStep, TextColor, TextType, TextWeight, button, card,
    dialog, layer_provider, popover, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let dialog_open = signal(false);
    let popover_open = signal(false);

    view().p(px(24.0)).child(
        layer_provider().child(
            v_stack()
                .gap(3.0)
                .child(
                    button("Open outer dialog")
                        .on_click(move || dialog_open.set(true)),
                )
                .child(
                    dialog("Outer dialog")
                        .is_open(move || Some(dialog_open.get()))
                        .on_open_change(move |next: &bool| {
                            if !*next {
                                popover_open.set(false);
                            }
                            dialog_open.set(*next);
                        })
                        .child(
                            v_stack()
                                .gap(3.0)
                                .child(
                                    astryx_text(
                                        "Native Rust overlays track nesting depth automatically: Escape closes the inner popover before the outer dialog.",
                                    )
                                    .text_type(TextType::Body)
                                    .color(Some(TextColor::Secondary)),
                                )
                                .child(
                                    popover()
                                        .label("Inner popover")
                                        .placement(LayerPlacement::Below)
                                        .alignment(Align::Start)
                                        .is_open(move || Some(popover_open.get()))
                                        .on_open_change(move |next: &bool| popover_open.set(*next))
                                        .child(button(move || {
                                            if popover_open.get() {
                                                "Close inner popover"
                                            } else {
                                                "Open inner popover"
                                            }
                                        }))
                                        .content(NodeContent::new(|| {
                                            card()
                                                .padding(Some(SpacingStep::from(3.0)))
                                                .children(Some(NodeContent::new(|| {
                                                    v_stack()
                                                        .gap(1.0)
                                                        .child(
                                                            astryx_text("Inner popover layer")
                                                                .text_type(TextType::Body)
                                                                .weight(Some(TextWeight::Bold)),
                                                        )
                                                        .child(
                                                            astryx_text(
                                                                "Dismisses first on Escape.",
                                                            )
                                                            .text_type(TextType::Supporting)
                                                            .color(Some(TextColor::Secondary)),
                                                        )
                                                })))
                                        })),
                                ),
                        ),
                ),
        ),
    )
}
