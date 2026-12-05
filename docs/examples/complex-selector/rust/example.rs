use astryx_nsh::{NodeContent, button, complex_selector};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let color = signal(SharedString::from("Accent"));
    let open = signal(false);
    view().w(px(280.)).child(
        complex_selector()
            .label("Theme swatch")
            .is_open_controlled(move || Some(open.get()))
            .on_open_change(move |next: &bool| open.set(*next))
            .trigger_label(move || Some(NodeContent::Text(color.get())))
            .content(Some(NodeContent::new(move || {
                view()
                    .gap(px(8.))
                    .child(button("Accent").on_click(move || {
                        color.set("Accent".into());
                        open.set(false);
                    }))
                    .child(button("Success").on_click(move || {
                        color.set("Success".into());
                        open.set(false);
                    }))
            }))),
    )
}
