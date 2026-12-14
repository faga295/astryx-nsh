use astryx_nsh::{
    BadgeVariant, ButtonSize, CallbackProp, CodeBlockLength, NodeContent, StackCrossAlignment,
    TextColor, TextType, badge, button, card, drawer, drawer_header, h_stack, layout,
    layout_content, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let drawer_open = signal(false);
    let status = signal(SharedString::from(
        "Click the header close button or open the live drawer.",
    ));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(420.0))))
            .child(
                card()
                    .padding(4.0)
                    .children(Some(NodeContent::new(move || {
                        v_stack()
                            .gap(3.0)
                            .child(
                                drawer_header()
                                    .title("Inspector")
                                    .subtitle(Some(NodeContent::from("Layer tokens and spacing")))
                                    .end_content(Some(NodeContent::new(|| {
                                        badge()
                                            .label(NodeContent::from("Beta"))
                                            .variant(BadgeVariant::Info)
                                    })))
                                    .has_divider(true)
                                    .on_open_change(Some(CallbackProp::sync(move |_: bool| {
                                        status.set("Close requested from header preview".into());
                                    }))),
                            )
                            .child(
                                text(
                                    "DrawerHeader aligns the title, subtitle, trailing badges, and close button at the top of a Drawer.",
                                )
                                .text_type(TextType::Body),
                            )
                    }))),
            )
            .child(
                h_stack()
                    .gap(2.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        button("Open in Drawer")
                            .size(ButtonSize::Sm)
                            .on_click(move || drawer_open.set(true)),
                    )
                    .child(
                        text(move || status.get())
                            .text_type(TextType::Supporting)
                            .color(TextColor::Secondary),
                    ),
            )
            .child(
                drawer()
                    .is_open(drawer_open)
                    .on_open_change(move |next: &bool| drawer_open.set(*next))
                    .label("Inspector")
                    .width(Some(CodeBlockLength::Points(360.0)))
                    .child(
                        layout()
                            .header(Some(NodeContent::new(move || {
                                drawer_header()
                                    .title("Inspector")
                                    .subtitle(Some(NodeContent::from("Layer tokens and spacing")))
                                    .end_content(Some(NodeContent::new(|| {
                                        badge()
                                            .label(NodeContent::from("Beta"))
                                            .variant(BadgeVariant::Info)
                                    })))
                                    .has_divider(true)
                                    .on_open_change(Some(CallbackProp::sync(move |next: bool| {
                                        drawer_open.set(next);
                                    })))
                            })))
                            .content(Some(NodeContent::new(|| {
                                layout_content().children(Some(NodeContent::new(|| {
                                    text(
                                        "Close with Escape, the scrim, or the DrawerHeader close button.",
                                    )
                                    .text_type(TextType::Body)
                                })))
                            }))),
                    ),
            ),
    )
}
