use astryx_nsh::{
    LayerPlacement, NodeContent, TextType, button, divider, heading, popover, text as astryx_text,
    v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_open = signal(false);

    view().p(px(24.0)).child(
        popover()
            .is_open(move || Some(is_open.get()))
            .on_open_change(move |next: &bool| is_open.set(*next))
            .has_auto_focus(Some(false))
            .placement(LayerPlacement::Below)
            .label("Settings")
            .width(Some(DefiniteLength::from(px(280.0))))
            .content(NodeContent::element(
                v_stack()
                    .gap(3.0)
                    .child(heading(4, "Settings"))
                    .child(divider())
                    .child(
                        astryx_text("Notifications, dark mode, and sound preferences.")
                            .text_type(TextType::Body),
                    ),
            ))
            .child(button("Settings")),
    )
}
