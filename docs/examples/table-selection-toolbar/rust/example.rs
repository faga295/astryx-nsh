use astryx_nsh::{
    ButtonVariant, CallbackProp, NodeContent, SectionEdge, SectionVariant, SpacingStep,
    StackCrossAlignment, StackMainAlignment, TableSelectionState, TextColor, TextType, button,
    h_stack, section, table_selection_toolbar, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let count = signal(3u32);
    view().p(px(24.0)).child(
        section()
            .variant(SectionVariant::Section)
            .padding(Some(SpacingStep::from(4.0)))
            .dividers(vec![
                SectionEdge::Top,
                SectionEdge::Bottom,
                SectionEdge::Start,
                SectionEdge::End,
            ])
            .children(Some(NodeContent::new(move || {
                v_stack()
                    .gap(3.0)
                    .child(
                        table_selection_toolbar()
                            .dividers(vec![SectionEdge::Bottom])
                            .selection(move || TableSelectionState {
                                selected_count: count.get(),
                                has_selection: count.get() > 0,
                                clear_selection: CallbackProp::sync(move |()| count.set(0)),
                            })
                            .start_content(Some(NodeContent::new(move || {
                                button("Archive")
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move || count.set(0))
                            }))),
                    )
                    .child(
                        h_stack()
                            .gap(3.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .h_align(Some(StackMainAlignment::Between))
                            .child(
                                text(move || {
                                    let n = count.get();
                                    if n > 0 {
                                        format!("{n} table rows selected.")
                                    } else {
                                        "No rows selected.".into()
                                    }
                                })
                                .text_type(TextType::Supporting)
                                .color(TextColor::Secondary),
                            )
                            .child(when(
                                move || count.get() == 0,
                                move || button("Select 3 rows").on_click(move || count.set(3)),
                            )),
                    )
            }))),
    )
}
