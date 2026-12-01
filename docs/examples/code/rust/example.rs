use astryx_nsh::{CodeColor, CodeSize, code};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(8.))
        .child(code("cargo test"))
        .child(
            text("Open ")
                .child(code("src/lib.rs"))
                .child(text(" to see the exports.")),
        )
        .child(
            code("Cargo.toml")
                .size(Some(CodeSize::Inherit))
                .color(CodeColor::Secondary),
        )
}
