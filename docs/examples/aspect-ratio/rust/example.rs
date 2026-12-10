use astryx_nsh::{
    AspectRatioFit, IconColor, IconSize, NodeContent, SpacingStep, StackCrossAlignment, StackWrap,
    TextColor, TextType, aspect_ratio, center, h_stack, icon, theme, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let item = |ratio: f32, width: f32, label: &'static str| {
        v_stack()
            .gap(SpacingStep::from(2.))
            .h_align(Some(StackCrossAlignment::Center))
            .child(
                view().w(px(width)).child(
                    aspect_ratio()
                        .ratio(ratio)
                        .fit(Some(AspectRatioFit::Cover))
                        .children(Some(NodeContent::new(|| {
                            view()
                                .size_full()
                                .rounded(px(12.))
                                .bg(theme::neutral)
                                .child(
                                    center()
                                        .height(Some(DefiniteLength::from(relative(1.))))
                                        .child(
                                            icon("image")
                                                .size(IconSize::Lg)
                                                .color(IconColor::Secondary),
                                        ),
                                )
                        }))),
                ),
            )
            .child(
                astryx_nsh::text(label)
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary)),
            )
    };

    view().p(px(24.)).child(
        h_stack()
            .gap(SpacingStep::from(4.))
            .v_align(Some(StackCrossAlignment::Start))
            .wrap(StackWrap::Wrap)
            .child(item(1., 120., "1 : 1"))
            .child(item(4. / 3., 160., "4 : 3"))
            .child(item(16. / 9., 213., "16 : 9")),
    )
}
