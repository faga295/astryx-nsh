use astryx_nsh::{SpinnerSize, spinner};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(spinner().size(SpinnerSize::Lg))
}
