use astryx_nsh::{ListDensity, ListEdge, ListStyle, list, list_item};
use nsh_core::prelude::*;

pub fn workspace_lists() -> impl IntoElement {
    let current = signal("Overview");
    let opens = signal(0_u32);
    let open = move |name| {
        current.set(name);
        opens.update(|count| *count += 1);
    };

    view()
        .gap(px(16.))
        .child(
            list()
                .header("Workspace")
                .has_dividers(true)
                .child(
                    list_item("Overview")
                        .description("Activity and recent files")
                        .interactive(true)
                        .selected(move || current.get() == "Overview")
                        .on_press(move || open("Overview")),
                )
                .child(
                    list_item("Members")
                        .interactive(true)
                        .disabled(true)
                        .on_press(move || open("Members")),
                )
                .child(
                    list_item("Reports")
                        .href("/reports")
                        .end_content(text("New"))
                        .selected(move || current.get() == "Reports")
                        .on_press(move || open("Reports")),
                ),
        )
        .child(
            list()
                .header("Setup steps")
                .density(ListDensity::Compact)
                .edge(ListEdge::Flush)
                .list_style(ListStyle::Decimal)
                .start(2)
                .child(list_item("Choose a workspace"))
                .child(list_item("Invite teammates")),
        )
        .child(text(move || {
            format!("Opened: {} ({})", current.get(), opens.get())
        }))
}
