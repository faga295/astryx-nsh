use astryx_nsh::{
    CheckboxChangeHandler, ScrollableAreaAxis, ScrollableAreaRole, checkbox_input, scrollable_area,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let show_history = signal(true);
    view()
        .gap(px(12.))
        .child(
            checkbox_input("Show activity history")
                .value(move || show_history.get())
                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                    show_history.set(checked)
                }))),
        )
        .child(
            scrollable_area("Workspace activity")
                .role(ScrollableAreaRole::Region)
                .height(Some(DefiniteLength::from(px(120.))))
                .padding(astryx_nsh::SpacingStep::from(2.))
                .child(row("Workspace opened"))
                .child(when(show_history, || {
                    [
                        row("Task created"),
                        row("Tests started"),
                        row("Tests passed"),
                        row("Changes reviewed"),
                    ]
                })),
        )
        .child(
            scrollable_area("Open files")
                .axis(ScrollableAreaAxis::Inline)
                .max_width(Some(DefiniteLength::from(px(256.))))
                .height(Some(DefiniteLength::from(px(48.))))
                .padding(astryx_nsh::SpacingStep::from(2.))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.))
                        .child(text("src/main.rs").w_32().flex_shrink_0())
                        .child(text("tests/app.rs").w_32().flex_shrink_0())
                        .child(text("README.md").w_32().flex_shrink_0()),
                ),
        )
}

fn row(label: &'static str) -> impl IntoElement {
    text(label).h_8().flex_shrink_0()
}
