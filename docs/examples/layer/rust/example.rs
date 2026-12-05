use astryx_nsh::{
    ButtonVariant, LayerInset, LayerToastConfig, LayerToastPosition, NodeContent, button,
    layer_provider, popover,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    layer_provider()
        .toast(Some(LayerToastConfig {
            position: Some(LayerToastPosition::TopEnd),
            max_visible: Some(3),
            inset: None,
        }))
        .inset(Some(LayerInset {
            block_start: Some(px(48.).into()),
            ..Default::default()
        }))
        .child(
            view()
                .gap(px(16.))
                .child(
                    popover()
                        .label("Context layer")
                        .is_open(move || Some(open.get()))
                        .on_open_change(move |next: &bool| open.set(*next))
                        .child(button("Open layer").variant(ButtonVariant::Primary))
                        .content(NodeContent::new(move || {
                            view()
                                .gap(px(8.))
                                .child(text("Anchored context layer"))
                                .child(button("Close").on_click(move || open.set(false)))
                        })),
                )
                .child(text(move || {
                    if open.get() {
                        "Layer: Open · Toast: topEnd"
                    } else {
                        "Layer: Closed · Toast: topEnd"
                    }
                })),
        )
}
