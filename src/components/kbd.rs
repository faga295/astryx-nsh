use crate::theme;
use nsh_core::{LineHeight, element::apple_keys, prelude::*};

#[derive(Clone, Debug, PartialEq, Props)]
pub struct KbdProps {
    /// Key names joined by '+'. Use "plus" for the literal plus key.
    pub keys: Prop<SharedString>,
}

fn key_names(key: &str, apple: bool) -> (String, String) {
    let (cap, spoken) = match key {
        "mod" if apple => ("⌘", "Command"),
        "mod" | "ctrl" => (if apple { "⌃" } else { "Ctrl" }, "Control"),
        "meta" => (if apple { "⌘" } else { "Win" }, "META"),
        "alt" => (if apple { "⌥" } else { "Alt" }, "Alt"),
        "shift" => (if apple { "⇧" } else { "Shift" }, "Shift"),
        "enter" | "return" => ("↵", "Enter"),
        "esc" | "escape" => ("Esc", "Escape"),
        "backspace" => ("⌫", "Backspace"),
        "tab" => ("⇥", "Tab"),
        "up" => ("↑", "Up arrow"),
        "down" => ("↓", "Down arrow"),
        "left" => ("←", "Left arrow"),
        "right" => ("→", "Right arrow"),
        "plus" => ("+", "Plus"),
        other => {
            let name = other.to_uppercase();
            return (name.clone(), name);
        }
    };
    (cap.into(), spoken.into())
}

/// Present a shortcut as keycaps with a single spoken name.
#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    dynamic(move || {
        let apple = apple_keys();
        let keys = props.keys.get();
        let (caps, names): (Vec<_>, Vec<_>) = keys
            .split('+')
            .map(|key| key_names(&key.trim().to_lowercase(), apple))
            .unzip();
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .role(AccessibilityRole::Image)
            .label(names.join(" + "))
            .children(caps.into_iter().map(|cap| {
                view()
                    .items_center()
                    .justify_center()
                    .min_w(px(20.))
                    .min_h(px(20.))
                    .px(px(4.))
                    .rounded(theme::radius_inner())
                    .bg(theme::neutral)
                    .border_b(px(2.))
                    .border_b_color(theme::border_emphasized())
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .font_weight(FontWeight::MEDIUM)
                    .select_none()
                    .accessibility_elements_hidden(true)
                    .child(
                        text(cap)
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(20.)))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::foreground),
                    )
            }))
    })
}
