use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, StackCrossAlignment, TextColor, TextJustify, TextType,
    TextWeight, ToastOptions, aspect_ratio, button, overlay, text as astryx_text, toast_viewport,
    use_toast, v_stack,
};
use nsh_core::{element::ImageSrc, prelude::*};

const LANDSCAPE_IMAGE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 520 292'%3E%3Cdefs%3E%3ClinearGradient id='sky' x1='0' y1='0' x2='0' y2='1'%3E%3Cstop offset='0%25' stop-color='%23dbeafe'/%3E%3Cstop offset='100%25' stop-color='%2393c5fd'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='520' height='292' fill='url(%23sky)'/%3E%3Ccircle cx='390' cy='76' r='34' fill='%23fef08a'/%3E%3Cpath d='M0 198 Q130 142 260 186 T520 174 L520 292 L0 292 Z' fill='%233b82f6'/%3E%3Cpath d='M0 232 Q160 196 320 226 T520 214 L520 292 L0 292 Z' fill='%231d4ed8'/%3E%3C/svg%3E";

#[component]
fn OverlayDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.0)).child(
        view()
            .w(px(520.0))
            .max_w(relative(1.0))
            .rounded(px(16.0))
            .overflow_hidden()
            .child(
                overlay()
                    .align(Align::Center)
                    .content(NodeContent::new(move || {
                        v_stack()
                            .gap(2.0)
                            .h_align(Some(StackCrossAlignment::Center))
                            .child(
                                astryx_text("Design system foundations")
                                    .text_type(TextType::Supporting)
                                    .weight(TextWeight::Bold)
                                    .color(TextColor::Inherit)
                                    .justify(TextJustify::Center),
                            )
                            .child(
                                button("Open gallery")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move || {
                                        let _ = show_toast.show(ToastOptions::new(
                                            "Demo: the gallery would open here",
                                        ));
                                    }),
                            )
                    }))
                    .children(Some(NodeContent::new(|| {
                        aspect_ratio()
                            .ratio(16.0 / 9.0)
                            .children(Some(NodeContent::new(|| {
                                image(ImageSrc::from(LANDSCAPE_IMAGE))
                                    .size_full()
                                    .role(AccessibilityRole::Image)
                                    .label("Abstract landscape")
                            })))
                    }))),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(overlay_demo())
}
