use astryx_nsh::{ButtonVariant, alert_dialog, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let status = signal("Active");

    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(
                    button("Delete project")
                        .variant(ButtonVariant::Destructive)
                        .on_click(move || {
                            status.set("Pending confirmation");
                            open.set(true);
                        }),
                )
                .child(button("Reset").on_click(move || status.set("Active"))),
        )
        .child(text(move || format!("Status: {}", status.get())))
        .child(
            alert_dialog()
                .is_open(move || open.get())
                .title("Delete project?")
                .description("This permanently removes the project and its deployments.")
                .action_label("Delete")
                .cancel_label(Some("Cancel".into()))
                .action_variant(ButtonVariant::Destructive)
                .on_open_change(move |next: &bool| {
                    open.set(*next);
                    if !*next && status.get_untracked() == "Pending confirmation" {
                        status.set("Cancelled");
                    }
                })
                .on_action(move || {
                    status.set("Project deleted");
                    open.set(false);
                }),
        )
}
