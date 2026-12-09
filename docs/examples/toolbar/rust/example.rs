use astryx_nsh::{
    ButtonSize, ButtonVariant, FieldSize, NodeContent, SectionEdge, SyncCallbackProp, button,
    selector, tab, tab_list, toolbar,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let current_tab = signal(SharedString::from("overview"));
    let status = signal(None::<SharedString>);
    view().p(px(24.)).child(
        toolbar()
            .label("Table actions")
            .size(Some(ButtonSize::Sm))
            .dividers(vec![SectionEdge::Bottom])
            .start_content(Some(NodeContent::new(move || {
                tab_list()
                    .value(move || current_tab.get())
                    .on_change(move |next: &SharedString| current_tab.set(next.clone()))
                    .child(tab().label("Overview").value("overview"))
                    .child(tab().label("Activity").value("activity"))
            })))
            .end_content(Some(NodeContent::List(vec![
                NodeContent::new(move || {
                    selector("Status")
                        .is_label_hidden(true)
                        .placeholder("Status")
                        .size(FieldSize::Sm)
                        .options(vec!["Open".into(), "In progress".into(), "Done".into()])
                        .value(status)
                        .on_change(Some(SyncCallbackProp::new(move |next| status.set(next))))
                }),
                NodeContent::new(|| {
                    button("New item")
                        .variant(ButtonVariant::Primary)
                        .size(Some(ButtonSize::Sm))
                }),
            ]))),
    )
}
