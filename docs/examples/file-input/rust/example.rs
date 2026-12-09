use astryx_nsh::{FileInputValue, file_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(FileInputValue::Empty);
    view().p(px(24.)).child(
        file_input()
            .label("Upload file")
            .width(DefiniteLength::from(px(350.)))
            .value(value)
            .placeholder("Drag files here or click to browse")
            .on_change(move |selected: &FileInputValue| value.set(selected.clone())),
    )
}
