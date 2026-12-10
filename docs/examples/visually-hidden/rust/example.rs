use astryx_nsh::{
    ButtonVariant, CardVariant, IconSize, NodeContent, StackCrossAlignment, StackMainAlignment,
    StackWrap, TextColor, TextType, ToastOptions, VisuallyHiddenTag, alert_dialog, card, h_stack,
    icon, icon_button, text, toast_viewport, use_toast, v_stack, visually_hidden,
};
use nsh_core::{LiveRegion, prelude::*};

#[component]
fn VisuallyHiddenDemo() -> impl IntoElement {
    let show_toast = use_toast();
    let confirm_open = signal(false);

    view().p(px(24.)).child(
        v_stack()
            .gap(5.0)
            .h_align(Some(StackCrossAlignment::Center))
            .child(
                h_stack()
                    .gap(6.0)
                    .v_align(Some(StackCrossAlignment::Stretch))
                    .wrap(StackWrap::Wrap)
                    .h_align(Some(StackMainAlignment::Center))
                    .child(
                        card().variant(CardVariant::Muted).child(
                            v_stack()
                                .gap(4.0)
                                .h_align(Some(StackCrossAlignment::Center))
                                .child(
                                    text("What you see")
                                        .text_type(TextType::Supporting)
                                        .color(Some(TextColor::Secondary)),
                                )
                                .child(
                                    h_stack()
                                        .gap(2.0)
                                        .child(
                                            icon_button("Download", NodeContent::new(|| icon("download")))
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move || {
                                                    let _ = show_toast.show(ToastOptions::new(
                                                        "Demo: the download action would run here",
                                                    ));
                                                }),
                                        )
                                        .child(
                                            icon_button("Share", NodeContent::new(|| icon("share")))
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move || {
                                                    let _ = show_toast.show(ToastOptions::new(
                                                        "Demo: the share action would run here",
                                                    ));
                                                }),
                                        )
                                        .child(
                                            icon_button("Delete", NodeContent::new(|| icon("delete")))
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move || confirm_open.set(true)),
                                        ),
                                ),
                        ),
                    )
                    .child(
                        card().variant(CardVariant::Muted).child(
                            v_stack()
                                .gap(4.0)
                                .h_align(Some(StackCrossAlignment::Start))
                                .child(
                                    h_stack()
                                        .gap(2.0)
                                        .v_align(Some(StackCrossAlignment::Center))
                                        .child(icon("microphone").size(IconSize::Sm))
                                        .child(
                                            text("What a screen reader hears")
                                                .text_type(TextType::Supporting)
                                                .color(Some(TextColor::Secondary)),
                                        ),
                                )
                                .child(
                                    v_stack()
                                        .gap(2.0)
                                        .child(text("Download, button").text_type(TextType::Body))
                                        .child(text("Share, button").text_type(TextType::Body))
                                        .child(text("Delete, button").text_type(TextType::Body)),
                                ),
                        ),
                    ),
            )
            .child(
                visually_hidden("Actions available: Download, Share, Delete.")
                    .tag(VisuallyHiddenTag::Div)
                    .accessibility_live_region(LiveRegion::Polite),
            )
            .child(
                alert_dialog()
                    .is_open(move || confirm_open.get())
                    .title("Delete this item?")
                    .description("This demo won't delete anything.")
                    .action_label("Delete")
                    .on_open_change(move |next: &bool| confirm_open.set(*next))
                    .on_action(move || {
                        confirm_open.set(false);
                        let _ = show_toast
                            .show(ToastOptions::new("Demo: the item would be deleted here"));
                    }),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(visually_hidden_demo())
}
