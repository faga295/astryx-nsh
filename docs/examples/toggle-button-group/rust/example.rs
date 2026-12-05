use astryx_nsh::{CollapsibleGroupType, CollapsibleValue, toggle_button, toggle_button_group};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Some(CollapsibleValue::Multiple(vec!["bold".into()])));
    toggle_button_group()
        .label("Text formatting")
        .group_type(CollapsibleGroupType::Multiple)
        .value(value)
        .on_change(move |next: &Option<CollapsibleValue>| value.set(next.clone()))
        .child(toggle_button().label("Bold").value(Some("bold".into())))
        .child(toggle_button().label("Italic").value(Some("italic".into())))
        .child(toggle_button().label("Underline").value(Some("underline".into())))
}
