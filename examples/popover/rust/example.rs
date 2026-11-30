use astryx_nsh::{ButtonVariant, CheckboxChangeHandler, button, checkbox_input, popover};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let include_archived = signal(false);
    let refreshed = signal(0);

    view()
        .flex_1()
        .w(relative(1.0))
        .gap(px(16.0))
        .child(
            view()
                .flex_row()
                .gap(px(16.0))
                .child(
                    popover()
                        .label("Project filters")
                        .is_modal(false)
                        .child(button("Filters"))
                        .is_open(move || Some(open.get()))
                        .on_open_change(move |next: &bool| open.set(*next))
                        .content(astryx_nsh::NodeContent::element(
                            view()
                                .gap(px(8.))
                                .child(
                                    checkbox_input("Include archived")
                                        .value(move || include_archived.get())
                                        .on_change(Some(CheckboxChangeHandler::new(
                                            move |checked, _| include_archived.set(checked),
                                        ))),
                                )
                                .child(
                                    button("Done")
                                        .variant(ButtonVariant::Primary)
                                        .on_click(move || open.set(false)),
                                ),
                        )),
                )
                .child(button("Refresh").on_click(move || refreshed.update(|count| *count += 1))),
        )
        .child(text(move || {
            if include_archived.get() {
                "Showing all projects"
            } else {
                "Showing active projects"
            }
        }))
        .child(text(move || format!("Refreshes: {}", refreshed.get())))
        .child(view().flex_1())
        .child(
            view().w(relative(1.0)).flex_row().justify_end().child(
                popover()
                    .label("View details")
                    .alignment(Align::End)
                    .child(button("Details"))
                    .content(astryx_nsh::NodeContent::element(text(
                        "Projects are listed by last activity.",
                    ))),
            ),
        )
}
