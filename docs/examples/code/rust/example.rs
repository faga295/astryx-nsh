use astryx_nsh::code;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(code("const count = 0"))
}
