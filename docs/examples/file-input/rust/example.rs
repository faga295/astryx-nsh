use astryx_nsh::{FileInputValue, file_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let files = signal(FileInputValue::Empty);
    file_input()
        .label("Attach a report")
        .accept(".txt,.pdf")
        .value(files)
        .on_change(move |selected: &FileInputValue| files.set(selected.clone()))
}
