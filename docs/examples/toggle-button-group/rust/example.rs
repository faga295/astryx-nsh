use astryx_nsh::{CollapsibleValue, toggle_button, toggle_button_group};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Some(CollapsibleValue::Single("grid".into())));
    view().p(px(24.)).child(
        toggle_button_group()
            .label("View mode")
            .value(value)
            .on_change(move |next: &Option<CollapsibleValue>| value.set(next.clone()))
            .child(toggle_button().label("List").value(Some("list".into())))
            .child(toggle_button().label("Grid").value(Some("grid".into())))
            .child(toggle_button().label("Board").value(Some("board".into()))),
    )
}
