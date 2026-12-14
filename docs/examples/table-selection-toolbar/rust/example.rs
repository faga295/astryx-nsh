use astryx_nsh::{
    ButtonVariant, CallbackProp, NodeContent, SpacingStep, TableSelectionState, button, section,
    table_selection_toolbar,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let count = signal(3u32);
    view()
        .gap(px(12.0))
        .p(px(24.0))
        .child(
            section()
                .padding(Some(SpacingStep::from(4.0)))
                .children(Some(NodeContent::new(move || {
                    table_selection_toolbar()
                        .selection(move || TableSelectionState {
                            selected_count: count.get(),
                            has_selection: count.get() > 0,
                            clear_selection: CallbackProp::sync(move |()| count.set(0)),
                        })
                        .start_content(Some(NodeContent::new(move || {
                            button("Archive")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move || count.set(0))
                        })))
                }))),
        )
        .child(when(
            move || count.get() == 0,
            move || button("Select 3 rows").on_click(move || count.set(3)),
        ))
}
