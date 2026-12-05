use astryx_nsh::{FormLayoutDirection, FormOptionality, form_layout, text_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        form_layout()
            .direction(FormLayoutDirection::HorizontalLabels)
            .default_optionality(Some(FormOptionality::Required))
            .child(text_input("Name").value(""))
            .child(text_input("Nickname").value("").is_optional(true)),
    )
}
