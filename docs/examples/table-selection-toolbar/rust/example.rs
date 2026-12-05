use astryx_nsh::{CallbackProp, TableSelectionState, button, table_selection_toolbar};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let count = signal(0u32);
    view()
        .child(button("Select three rows").on_click(move || count.set(3)))
        .child(
            table_selection_toolbar().selection(move || TableSelectionState {
                selected_count: count.get(),
                has_selection: count.get() > 0,
                clear_selection: CallbackProp::sync(move |()| count.set(0)),
            }),
        )
}
