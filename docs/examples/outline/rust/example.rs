use astryx_nsh::{
    CallbackProp, NodeContent, OutlineDensity, OutlineItem, button, heading, outline,
    outline_target,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let sections: Vec<_> = [
        ("overview", "Overview", 1),
        ("installation", "Installation", 2),
        ("shortcuts", "Keyboard shortcuts", 3),
    ]
    .into_iter()
    .map(|(id, label, level)| OutlineItem {
        id: id.into(),
        label: label.into(),
        level,
    })
    .collect();
    let viewport = element_ref();
    let arrived = signal(String::from("Choose a section"));
    view()
        .gap(px(8.))
        .child(
            outline()
                .items(sections.clone())
                .label(Some("Guide contents".into()))
                .density(OutlineDensity::Compact)
                .scroll_container_ref(Prop::new(viewport.into()))
                .on_navigate_end(Some(CallbackProp::sync(move |id: SharedString| {
                    arrived.set(format!("Reading {id}"))
                }))),
        )
        .child(text(move || arrived.get()))
        .child(
            scroll()
                .element_ref(&viewport)
                .h(px(140.))
                .children(sections.into_iter().map(|item| {
                    let content = if item.id.as_ref() == "installation" {
                        outline_target()
                            .id(item.id)
                            .label(Some(item.label))
                            .children(Some(NodeContent::element(
                                view().child(text("Installation checklist")).child(
                                    button("Check installation").on_click(move || {
                                        arrived.set("Installation checked".into())
                                    }),
                                ),
                            )))
                            .into_element()
                    } else {
                        heading(2, item.label).id(Some(item.id)).into_element()
                    };
                    view().h(px(140.)).flex_shrink_0().child(content)
                })),
        )
}
