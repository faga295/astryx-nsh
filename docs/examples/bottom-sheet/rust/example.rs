use astryx_nsh::{BottomSheetSnapPoint, bottom_sheet, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    view()
        .gap(px(12.))
        .child(button("Open bottom sheet").on_click(move || open.set(true)))
        .child(
            bottom_sheet()
                .is_open(open)
                .label("Share options")
                .snap_points(vec![
                    BottomSheetSnapPoint::Fraction(0.45),
                    BottomSheetSnapPoint::Fraction(0.85),
                ])
                .on_open_change(move |next: &bool| open.set(*next))
                .child(
                    view()
                        .gap(px(12.))
                        .child(text("Choose how to share this project."))
                        .child(button("Done").on_click(move || open.set(false))),
                ),
        )
}
