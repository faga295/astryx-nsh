use astryx_nsh::{
    ButtonVariant, CheckboxChangeHandler, PopoverEvent, button, checkbox_input, popover,
};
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
                        .trigger(button("Filters"))
                        .open(move || Some(open.get()))
                        .on_open_change(move |event: &PopoverEvent| {
                            if let PopoverEvent::OpenChange(next, _) = event {
                                open.set(*next);
                            }
                        })
                        .child(
                            checkbox_input("Include archived")
                                .value(move || include_archived.get())
                                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                                    include_archived.set(checked)
                                }))),
                        )
                        .child(
                            button("Done")
                                .variant(ButtonVariant::Primary)
                                .on_click(move || open.set(false)),
                        ),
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
                    .align(Align::End)
                    .trigger(button("Details"))
                    .child(text("Projects are listed by last activity.")),
            ),
        )
}
