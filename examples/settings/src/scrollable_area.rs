use astryx_nsh::{ScrollableAreaAxis, ScrollableAreaRole, checkbox, scrollable_area};
use nsh_core::prelude::*;

pub fn example() -> impl IntoElement {
    let show_history = signal(true);
    view()
        .gap(px(12.))
        .child(
            checkbox("Show activity history")
                .checked(show_history)
                .on_change(move |checked: &bool| show_history.set(*checked)),
        )
        .child(
            scrollable_area("Workspace activity")
                .role(ScrollableAreaRole::Region)
                .height(Some(px(120.)))
                .padding(px(8.))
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
                .max_width(Some(px(256.)))
                .height(Some(px(48.)))
                .padding(px(8.))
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
