use astryx_nsh::{
    BottomSheetHeight, NodeContent, SpacingStep, TextType, bottom_sheet, button, heading, section,
    v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    view()
        .p(px(24.))
        .child(button("Open sheet").on_click(move || open.set(true)))
        .child(
            bottom_sheet()
                .is_open(open)
                .label("Filters")
                .height(BottomSheetHeight::Hug)
                .on_open_change(move |next: &bool| open.set(*next))
                .child(section().padding(4.0).children(Some(NodeContent::new(
                    move || {
                        v_stack()
                            .gap(SpacingStep::from(2.))
                            .child(heading(3, "Filters"))
                            .child(
                                astryx_nsh::text("Choose filters to narrow the results.")
                                    .text_type(TextType::Body),
                            )
                            .child(button("Done").on_click(move || open.set(false)))
                    },
                )))),
        )
}
