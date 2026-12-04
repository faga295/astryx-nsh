use super::Palette;
use crate::{
    NodeContent, TextEntryEvent, TextEntryHandler,
    components::{
        chat::slot,
        field::local,
        text_entry::{bind_editor_keys, editor_key},
    },
};
use nsh_core::{AccessibilityState, SubmitBehavior, element::input, prelude::*};
use std::{cell::Cell, rc::Rc};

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
        let action = move |key: &str| {
            if let Some(p) = palette
                && !composing
                && p.open.get_untracked()
            {
                p.input_key(key);
            }
        };
        if let Some(listener) = props.on_key_down.get_untracked() {
            let keyboard = editor_key(key, shift);
            let event = snapshot(Some(&keyboard));
            let allowed = Rc::new(Cell::new(false));
            let decision = allowed.clone();
            let call = listener.call_with_after(
                event.clone(),
                Some(Box::new(move || {
                    decision.set(!event.default_prevented());
                })),
            );
            owner.run(|| {
                spawn(async move {
                    if call.await.is_ok() && allowed.get() {
                        action(&keyboard.key);
                    }
                })
            });
        } else {
            action(key);
        }
    };
    effect(move || {
        if !focused.get() || composing.get() {
            return;
        }
        let observing = props.on_key_down.get().is_some();
        bind_editor_keys(palette.is_some(), observing, key_down);
    });
    view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .child(crate::icon("search").size(crate::IconSize::Sm))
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
                    props.has_auto_focus.get()
                        && palette.is_none_or(|p| !p.inline.get())
                        && inline_dialog.is_none_or(|inline| !inline.get())
                })
                .auto_correct(false)
                .return_key_type(nsh_core::ReturnKeyType::Search)
                .value(move || value().to_string())
                .flex_1()
                .min_w(px(0.))
                .h(px(36.))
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
                        p.query.set(next.clone());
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
            move || palette.is_some_and(|p| p.search.loading()),
            || {
                crate::spinner()
                    .size(crate::SpinnerSize::Sm)
                    .accessibility_elements_hidden(true)
            },
        ))
        .child(slot(props.end_content, cx.__host(), "endContent"))
}
