//! Shared clear (✕) button for clearable inputs and custom input surfaces.
use super::{
    field::{local, tip},
    interaction::{self, InteractiveChromeOptions},
};
use crate::{ButtonClickHandler, IconColor, IconSize};
use nsh_core::{Cursor, EdgeInsets, prelude::*};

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
    let button = interaction::interactive_chrome(
        view()
            .role(AccessibilityRole::Button)
            .label(label)
            .focusable(true)
            .w(px(20.))
            .h(px(20.))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(crate::theme::radius_inner())
            .hit_slop(move || {
                use nsh_core::{element::idiom, platform::Idiom};
                let extra = if matches!(idiom(), Idiom::Phone | Idiom::Pad) {
                    12.0
                } else {
                    2.0
                };
                EdgeInsets::all(px(extra))
            })
            .tooltip(tip(move || local("Clear", "清除").into()))
            .on_press(move |press: &PressEvent| {
                super::interactive_card::activate(
                    *press,
                    click_handler.get_untracked(),
                    None,
                );
            })
            .child(icon),
        || true,
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    );
    // A non-focusable wrapper stops the web backend from blurring an active
    // field when the pointer presses this button, matching upstream's
    // prevented pointerdown/mousedown, while the button keeps its own
    // keyboard tab stop.
    view()
        .w(px(20.))
        .h(px(20.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .focusable(false)
        .cursor(Cursor::Pointer)
        .child(button)
}

/// The clear button the built-in inputs use, for a custom input that needs the
/// same themed clear action. It shows a localized "Clear" tooltip and takes
/// its accessible name from `label`.
#[component]
pub fn InputClearButton(props: InputClearButtonProps) -> impl IntoElement {
    render_clear_button(props.label, props.click_handler, props.icon_class_name)
}
