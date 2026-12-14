use super::Palette;
use crate::{
    NodeContent, TextEntryEvent, TextEntryHandler,
    components::{chat::slot, field::local, text_entry::editor_key},
};
use nsh_core::{
    AccessibilityState, SubmitBehavior,
    element::{KeyOptions, input},
    prelude::*,
};
use std::time::Duration;

const SPINNER_DELAY_MS: u64 = 150;

fn bind_palette_keys(
    has_palette: bool,
    is_inline: bool,
    observes_keys: bool,
    handler: impl Fn(&'static str, bool) + Copy + 'static,
) {
    for (stroke, key) in [
        ("up", "ArrowUp"),
        ("down", "ArrowDown"),
        ("pageup", "PageUp"),
        ("pagedown", "PageDown"),
        ("escape", "Escape"),
        ("tab", "Tab"),
        ("shift+tab", "Tab"),
        ("left", "ArrowLeft"),
        ("right", "ArrowRight"),
        ("home", "Home"),
        ("end", "End"),
        ("delete", "Delete"),
    ] {
        if key == "Escape" {
            // Modal CommandPalette leaves Escape unclaimed so Dialog's shared
            // dismissal stack closes nested overlays on the first press, unless
            // the caller attached `on_key_down` to observe or cancel it.
            let bind_escape = (has_palette && is_inline) || observes_keys;
            if !bind_escape {
                continue;
            }
            on_key_with(
                stroke,
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    pass_through: !has_palette,
                    repeat: false,
                    ..Default::default()
                },
                move |_| handler(key, false),
            );
            continue;
        }
        let navigation = matches!(
            key,
            "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Tab"
        );
        let owned = has_palette && navigation;
        if !owned && !observes_keys {
            continue;
        }
        on_key_with(
            stroke,
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                for_focus: true,
                pass_through: !owned || key == "Tab",
                repeat: key != "Tab",
                ..Default::default()
            },
            move |_| handler(key, stroke == "shift+tab"),
        );
    }
}

/// Popup attributes supplied by a standalone input's caller.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct CommandPaletteInputPopup {
    pub expanded: Option<bool>,
    pub has_listbox: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteInputProps {
    pub value: Prop<Option<SharedString>>,
    pub on_value_change: Prop<Option<crate::SyncCallbackProp<SharedString>>>,
    pub on_change: Prop<Option<crate::TextEntryHandler>>,
    /// Runs before the palette handles a navigation key. preventDefault skips its action.
    pub on_key_down: Prop<Option<TextEntryHandler>>,
    /// Receives the current input value when focus enters the field.
    pub on_focus: Prop<Option<TextEntryHandler>>,
    /// Receives the current input value when focus leaves the field.
    pub on_blur: Prop<Option<TextEntryHandler>>,
    #[prop(default = true)]
    pub has_auto_focus: Prop<bool>,
    pub placeholder: Prop<Option<SharedString>>,
    pub label: Prop<Option<SharedString>>,
    /// Standalone field role. A surrounding palette owns its combobox role.
    pub role: Prop<Option<AccessibilityRole>>,
    /// Preserve an omitted expanded value when the caller owns the popup.
    pub popup: Prop<Option<CommandPaletteInputPopup>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
}
/// The search field that controls its parent command palette.
#[component]
pub fn CommandPaletteInput(
    props: CommandPaletteInputProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let palette = use_context::<Palette>();
    let inline_dialog = crate::components::dialog::inline_context();
    let standalone = signal(SharedString::default());
    let composing = signal(false);
    let focused = signal(false);
    let owner = Owner::current();
    let value = move || {
        props
            .value
            .get()
            .unwrap_or_else(|| palette.map_or_else(|| standalone.get(), |p| p.query.get()))
    };
    let snapshot = move |key: Option<&KeyEvent>| {
        TextEntryEvent::snapshot(None, value(), key, composing.get_untracked(), None)
    };
    let focus_change = move |next: bool| {
        focused.set(next);
        let listener = if next { props.on_focus } else { props.on_blur };
        if let Some(listener) = listener.get_untracked() {
            let call = listener.call(snapshot(None));
            owner.run(|| {
                spawn(async move {
                    let _ = call.await;
                })
            });
        }
    };
    let key_down = move |key: &str, shift: bool| {
        let composing = composing.get_untracked();
        let action = move |key: &str, allow_modal_escape: bool| {
            if let Some(p) = palette
                && !composing
                && p.open.get_untracked()
            {
                if key == "Escape" && allow_modal_escape && !p.inline.get_untracked() {
                    p.close();
                } else {
                    p.input_key(key);
                }
            }
        };
        if let Some(listener) = props.on_key_down.get_untracked() {
            let keyboard = editor_key(key, shift);
            let event = snapshot(Some(&keyboard));
            let call = listener.call_with_after(event.clone(), Some(event.seal_callback()));
            owner.run(|| {
                spawn(async move {
                    if call.await.is_ok() && !event.action_prevented() {
                        action(&keyboard.key, true);
                    }
                })
            });
        } else {
            action(key, false);
        }
    };
    effect(move || {
        if !focused.get() || composing.get() {
            return;
        }
        let observing = props.on_key_down.get().is_some();
        let is_inline = palette.is_some_and(|p| p.inline.get());
        bind_palette_keys(palette.is_some(), is_inline, observing, key_down);
    });
    // Delay loading spinner visibility by 150ms (matching upstream `@starting-style`
    // + `transitionDelay: 150ms`) so fast searches never flicker.
    let spinner_visible = signal(false);
    effect(move || {
        if !palette.is_some_and(|p| p.search.loading()) {
            spinner_visible.set(false);
            return;
        }
        spinner_visible.set(false);
        spawn(async move {
            nsh_core::element::timer(Duration::from_millis(SPINNER_DELAY_MS)).await;
            if palette.is_some_and(|p| p.search.loading()) {
                spinner_visible.set(true);
            }
        });
    });
    view()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .px(px(16.))
        .py(px(12.))
        .flex_shrink_0()
        .text_color(crate::theme::foreground)
        .child(
            crate::icon("search")
                .size(crate::IconSize::Sm)
                .color(crate::IconColor::Secondary),
        )
        .child(slot(props.start_content, cx.__host(), "startContent"))
        .child(
            input()
                .role(move || {
                    if palette.is_some() {
                        AccessibilityRole::Combobox
                    } else {
                        props.role.get().unwrap_or(AccessibilityRole::Search)
                    }
                })
                .label(move || {
                    props
                        .label
                        .get()
                        .unwrap_or_else(|| local("Search commands", "搜索命令").into())
                })
                .placeholder(move || {
                    props
                        .placeholder
                        .get()
                        .unwrap_or_else(|| local("Search…", "搜索……").into())
                        .to_string()
                })
                .auto_focus(move || {
                    let is_inline = palette
                        .map(|p| p.inline.get())
                        .or_else(|| inline_dialog.map(|inline| inline.get()))
                        .unwrap_or(false);
                    props.has_auto_focus.get() && !is_inline
                })
                .auto_correct(false)
                .return_key_type(nsh_core::ReturnKeyType::Search)
                .value(move || value().to_string())
                .flex_1()
                .min_w(px(0.))
                .h(px(24.))
                .text_size(px(14.))
                .text_color(crate::theme::foreground)
                .accessibility_controls(move || {
                    palette
                        .filter(|p| p.rows.with(|r| !r.is_empty()))
                        .map(|p| p.list)
                })
                .accessibility_active_descendant(move || {
                    palette.and_then(|p| {
                        p.active
                            .get()
                            .and_then(|i| p.refs.with(|r| r.get(i).copied()))
                    })
                })
                .accessibility_state(move || AccessibilityState {
                    expanded: match palette {
                        Some(p) => Some(p.open.get() && p.rows.with(|r| !r.is_empty())),
                        None => match props.popup.get() {
                            Some(popup) => popup.expanded,
                            None => (props.role.get() == Some(AccessibilityRole::Combobox))
                                .then_some(true),
                        },
                    },
                    has_popup: props
                        .popup
                        .get()
                        .and_then(|popup| popup.has_listbox)
                        .unwrap_or(palette.is_some()),
                    busy: palette.is_some_and(|p| p.search.loading()),
                    ..Default::default()
                })
                .on_change(move |s: &str| {
                    let next: SharedString = s.to_owned().into();
                    standalone.set(next.clone());
                    let value_handler = props.on_value_change.get_untracked();
                    let change_handler = props.on_change.get_untracked();
                    let composing = composing.get_untracked();
                    if value_handler.is_none()
                        && let Some(p) = palette
                    {
                        p.set_query(next.clone());
                    }
                    if value_handler.is_some() || change_handler.is_some() {
                        spawn(async move {
                            if let Some(handler) = value_handler {
                                let _ = handler.call(next.clone()).await;
                            }
                            if let Some(handler) = change_handler {
                                let event = crate::TextEntryEvent::snapshot(
                                    None, next, None, composing, None,
                                );
                                let _ = handler.call(event).await;
                            }
                        });
                    }
                })
                .on_composition_change(move |e: &nsh_core::element::Composition| {
                    composing.set(e.composing)
                })
                .submit_behavior(SubmitBehavior::Submit)
                .on_submit(move |_: &str| {
                    if !composing.get_untracked() {
                        key_down("Enter", false);
                    }
                })
                .on_key_press(move |key: &str| {
                    // Named navigation keys use the focus-scoped shortcuts above.
                    // Return uses the submit event, which also reaches soft keyboards.
                    if props.on_key_down.get_untracked().is_some()
                        && (key.chars().count() == 1 || key == "Backspace")
                    {
                        key_down(key, false);
                    }
                })
                .on_focus(move || focus_change(true))
                .on_blur(move || focus_change(false)),
        )
        .child(when(
            move || spinner_visible.get() || props.end_content.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(4.))
                    .flex_shrink_0()
                    .child(when(
                        move || spinner_visible.get(),
                        || {
                            crate::spinner()
                                .size(crate::SpinnerSize::Sm)
                                .accessibility_elements_hidden(true)
                        },
                    ))
                    .child(slot(props.end_content, cx.__host(), "endContent"))
            },
        ))
}
