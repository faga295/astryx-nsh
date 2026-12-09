use astryx_nsh::{
    LayerPlacement, NodeContent, SpacingStep, TextColor, TextType, TextWeight, button, card,
    center, layer_provider, popover, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    view().p(px(24.)).child(
        layer_provider().child(
            center().height(DefiniteLength::from(px(220.))).child(
                popover()
                    .label("Anchored content")
                    .placement(LayerPlacement::Below)
                    .alignment(Align::Center)
                    .is_open(move || Some(open.get()))
                    .on_open_change(move |next: &bool| open.set(*next))
                    .child(button(move || {
                        if open.get() {
                            "Hide layer"
                        } else {
                            "Show layer"
                        }
                    }))
                    .content(NodeContent::new(|| {
                        card()
                            .padding(Some(SpacingStep::from(3.)))
                            .children(Some(NodeContent::new(|| {
                                v_stack()
                                    .gap(1.0)
                                    .child(
                                        astryx_text("Anchored content")
                                            .text_type(TextType::Body)
                                            .weight(Some(TextWeight::Bold)),
                                    )
                                    .child(
                                        astryx_text(
                                            "useLayer provides positioning; you own semantics and surface.",
                                        )
                                        .text_type(TextType::Body)
                                        .color(Some(TextColor::Secondary)),
                                    )
                            })))
                    })),
            ),
        ),
    )
}
