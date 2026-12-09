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
    let fg_memo = computed(theme::on_accent);
    theme::provide_foreground_override(fg_memo);
    provide_context(super::icon::IconSlotSize(computed(|| crate::IconSize::Sm)));
    let mounted = signal(0u64);
    let generation = std::rc::Rc::new(std::cell::Cell::new(0u64));
    view()
        .size(px(32.0))
        .rounded_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .bg(theme::accent)
        .text_color(move || {
            let fg = fg_memo.get();
            // Work around nsh-core 0.8.0: JS nestedContent text nodes mounted into an
            // already-styled parent do not trigger mark_inheriting_text until text_color
            // updates after the slot mounts.
            if mounted.get() > 0 {
                fg
            } else {
                AdaptiveColor::new(fg.light.opacity(0.996), fg.dark.opacity(0.996))
            }
        })
        .child(dynamic(move || {
            let icon = props.icon.get();
            let current = generation.get().wrapping_add(1);
            generation.set(current);
            if mounted.get_untracked() != 0 {
                mounted.set(0);
            }
            view()
                .items_center()
                .justify_center()
                .on_layout(move |_: &Bounds<Points>| {
                    if mounted.get_untracked() != current {
                        mounted.set(current);
                    }
                })
                .child(super::icon::render_icon(&icon, host, "icon", px(16.0)))
        }))
}
