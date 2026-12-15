//! Shared clear (✕) button for clearable inputs and custom input surfaces.
use super::{
    field::{local, tip},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
};
use crate::{ButtonClickHandler, IconColor, IconSize};
use nsh_core::{PointerEvents, prelude::*};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputClearButtonProps {
    /// Contextual accessible name for the action, for example "Clear Search".
    pub label: Prop<SharedString>,
    /// Called with the native click event when a pointer press, Enter, or Space
    /// activates the button.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Extra class names merged onto the clear glyph.
    #[prop(rename = "iconClassName")]
    pub icon_class_name: Prop<Option<SharedString>>,
}

pub(super) fn render_clear_button(
    label: impl IntoReactive<SharedString>,
    click_handler: Prop<Option<ButtonClickHandler>>,
    icon_class_name: Prop<Option<SharedString>>,
) -> View {
    let icon = crate::icon("close")
        .size(IconSize::Sm)
        .color(IconColor::Secondary)
        .app_class(icon_class_name);
    let hit_slop = move || {
        use nsh_core::{EdgeInsets, element::idiom, platform::Idiom};
        if matches!(idiom(), Idiom::Phone | Idiom::Pad) {
            let rtl = super::field::effective_rtl();
            EdgeInsets {
                top: px(12.),
                bottom: px(12.),
                left: px(if rtl { 12. } else { 2. }),
                right: px(if rtl { 2. } else { 12. }),
            }
        } else {
            EdgeInsets::all(px(2.))
        }
    };
    // The pointer target stays non-focusable so a tap or click never steals
    // an active field's focus (matching upstream's prevented pointerdown /
    // mousedown). A full-size keyboard proxy sits inside it with pointer
    // events disabled, giving Tab/Enter/Space a focusable, pressable stop.
    let key_proxy = view()
        .absolute()
        .inset(px(0.))
        .flex()
        .items_center()
        .justify_center()
        .focusable(true)
        .pointer_events(PointerEvents::None)
        .role(AccessibilityRole::None)
        .rounded(move || crate::theme::radius_inner())
        .focus_visible(|s| {
            interaction::focus_ring_style(s, FocusRingTone::Accent)
        })
        .on_press(move |press: &PressEvent| {
            super::interactive_card::activate(
                *press,
                click_handler.get_untracked(),
                None,
            );
        })
        .child(icon);
    interaction::interactive_chrome(
        view()
            .relative()
            .role(AccessibilityRole::Button)
            .label(label)
            .focusable(false)
            .w(px(20.))
            .h(px(20.))
            .flex_shrink_0()
            .rounded(move || crate::theme::radius_inner())
            .hit_slop(hit_slop)
            .tooltip(tip(move || local("Clear", "清除").into()))
            .on_press(move |press: &PressEvent| {
                super::interactive_card::activate(
                    *press,
                    click_handler.get_untracked(),
                    None,
                );
            })
            .child(key_proxy),
        || true,
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    )
}

/// The clear button the built-in inputs use, for a custom input that needs the
/// same themed clear action. It shows a localized "Clear" tooltip and takes
/// its accessible name from `label`.
#[component]
pub fn InputClearButton(props: InputClearButtonProps) -> impl IntoElement {
    render_clear_button(props.label, props.click_handler, props.icon_class_name)
}
