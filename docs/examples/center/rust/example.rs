use astryx_nsh::{ButtonSize, ButtonVariant, CenterAxis, button, center, theme};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let axis = signal(CenterAxis::Both);

    let axis_button = move |label: &'static str, target: CenterAxis| {
        button(label)
            .size(ButtonSize::Sm)
            .variant(move || {
                if axis.get() == target {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                }
            })
            .on_click(move || axis.set(target))
    };

    view()
        .w(px(320.))
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(axis_button("Both", CenterAxis::Both))
                .child(axis_button("Horizontal", CenterAxis::Horizontal))
                .child(axis_button("Vertical", CenterAxis::Vertical)),
        )
        .child(
            view()
                .rounded(px(8.))
                .border_1()
                .border_color(theme::border)
                .bg(theme::neutral)
                .child(
                    center()
                        .axis(axis)
                        .width(DefiniteLength::from(px(280.)))
                        .height(DefiniteLength::from(px(112.)))
                        .padding(2.0)
                        .child(
                            view()
                                .rounded(px(6.))
                                .bg(theme::surface)
                                .border_1()
                                .border_color(theme::border)
                                .px(px(12.))
                                .py(px(6.))
                                .child(text(move || match axis.get() {
                                    CenterAxis::Both => "Axis: both",
                                    CenterAxis::Horizontal => "Axis: horizontal",
                                    CenterAxis::Vertical => "Axis: vertical",
                                })),
                        ),
                ),
        )
        .child(
            view()
                .rounded(px(8.))
                .border_1()
                .border_color(theme::border)
                .child(
                    center()
                        .is_inline(true)
                        .padding_inline(3.0)
                        .padding_block(1.5)
                        .child(text("Inline center")),
                ),
        )
}
