use astryx_nsh::{
    LayerInset, LayerPlacement, LayerToastConfig, LayerToastPosition, NodeContent, SpacingStep,
    TextColor, TextType, TextWeight, button, card, center, layer_provider, popover,
    text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    view().p(px(24.0)).child(
        layer_provider()
            .inset(Some(LayerInset {
                block_start: Some(DefiniteLength::from(px(48.0))),
                ..Default::default()
            }))
            .toast(Some(LayerToastConfig {
                position: Some(LayerToastPosition::TopEnd),
                max_visible: Some(3),
                inset: None,
            }))
            .child(
                center().height(DefiniteLength::from(px(220.0))).child(
                    popover()
                        .label("Anchored layer")
                        .placement(LayerPlacement::Below)
                        .alignment(Align::Center)
                        .is_open(move || Some(open.get()))
                        .on_open_change(move |next: &bool| open.set(*next))
                        .child(button(move || {
                            if open.get() {
                                "Hide anchored layer"
                            } else {
                                "Show anchored layer"
                            }
                        }))
                        .content(NodeContent::new(|| {
                            card()
                                .padding(Some(SpacingStep::from(3.0)))
                                .children(Some(NodeContent::new(|| {
                                    v_stack()
                                        .gap(1.0)
                                        .child(
                                            astryx_text("Layer content")
                                                .text_type(TextType::Body)
                                                .weight(Some(TextWeight::Bold)),
                                        )
                                        .child(
                                            astryx_text(
                                                "Configured with 48pt blockStart inset and topEnd toasts.",
                                            )
                                            .text_type(TextType::Supporting)
                                            .color(Some(TextColor::Secondary)),
                                        )
                                })))
                        })),
                ),
            ),
    )
}
