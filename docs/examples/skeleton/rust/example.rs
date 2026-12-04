use astryx_nsh::{CodeBlockLength, SkeletonRadius, skeleton};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            skeleton()
                .width(Some(CodeBlockLength::Points(36.)))
                .height(Some(CodeBlockLength::Points(36.)))
                .radius(SkeletonRadius::Rounded),
        )
        .child(
            skeleton()
                .width(Some(CodeBlockLength::Css("70%".into())))
                .height(Some(CodeBlockLength::Points(16.)))
                .index(1u32),
        )
}
