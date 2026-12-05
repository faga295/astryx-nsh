//! Circular accent icon badge for navigation headings.
use super::node_content::NodeContent;
use crate::theme;
use nsh_core::prelude::*;

/// Props for NavIcon.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct NavIconProps {
    /// Icon content rendered inside the circular accent container.
    pub icon: Prop<NodeContent>,
}

/// Circular 32x32 accent container wrapping a 16pt navigation icon.
#[component]
pub fn NavIcon(props: NavIconProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    view()
        .size(px(32.0))
        .rounded_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .bg(theme::accent)
        .text_color(theme::on_accent)
        .child(dynamic(move || {
            super::icon::render_icon(&props.icon.get(), host, "icon", px(16.0))
        }))
}
