use crate::{IconSize, NodeContent, icon, theme};
use nsh_base::{OpenChangeReason, TooltipEvent};
use nsh_core::{AccessibilityState, prelude::*};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InfoTipProps {
    /// Short, noninteractive help shown on hover, focus or activation.
    pub content: Prop<NodeContent>,
    /// Accessible name of the info button.
    pub label: Prop<Option<SharedString>>,
    #[prop(default = IconSize::Sm)]
    pub size: Prop<IconSize>,
}

#[component]
pub fn InfoTip(props: InfoTipProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let outer_surface = theme::inherits_surface_foreground();
    let outer_icon = theme::icon_foreground_inheritance();
    theme::enable_surface_foreground_inheritance();
    let shown = signal(false);
    let pinned = signal(false);
    let tip = element_ref();
    effect(move || {
        if shown.get() {
            on_key_with(
                "escape",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    repeat: false,
                    ..Default::default()
                },
                move |_| {
                    shown.set(false);
                    pinned.set(false);
                },
            );
        }
    });
    let popup = nsh_base::tooltip()
        .open(move || Some(shown.get()))
        .on_open_change(move |event: &TooltipEvent| {
            if let TooltipEvent::OpenChange(open, reason) = event {
                if !open && pinned.get_untracked() && *reason == OpenChangeReason::Hover {
                    return;
                }
                shown.set(*open);
                if !open {
                    pinned.set(false);
                }
            }
        })
        .rounded(px(6.))
        .px(px(8.))
        .py(px(4.))
        .bg(theme::inverse_surface)
        .text_color(theme::surface)
        .child(theme::inverse_surface_scope({
            let host = cx.__host();
            let content = props.content;
            move || {
                view()
                    .element_ref(&tip)
                    .child(dynamic(move || content.get().render(host, "content")))
            }
        }));
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| super::field::local("More information", "更多信息").into())
        })
        .accessibility_state(move || AccessibilityState {
            expanded: Some(pinned.get()),
            ..Default::default()
        })
        .accessibility_controls(move || shown.get().then_some(tip))
        .accessibility_description(move || {
            super::text::scalar_text(&props.content.get()).unwrap_or_default()
        })
        .items_center()
        .justify_center()
        .self_start()
        .p(px(2.))
        .rounded_full()
        .cursor_pointer()
        .style_with(move |s| {
            if outer_surface || outer_icon.is_some_and(|flag| flag.get()) {
                s
            } else {
                s.text_color(theme::ambient_foreground())
            }
        })
        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
        .on_press(move || {
            let next = !pinned.get_untracked();
            pinned.set(next);
            shown.set(next);
        })
        .tooltip(popup)
        .child(icon("info").size(move || Some(props.size.get())))
}
