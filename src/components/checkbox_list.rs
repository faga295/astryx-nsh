//! Multi-select checkbox list supporting collection mode with per-item async loading
//! and standalone item mode.
use super::{
    button::{ButtonClickEvent, ButtonClickHandler},
    callback::{CallbackProp, SyncCallbackProp},
    field::{FieldLabelIds, field_props},
};
use crate::{
    CheckboxChangeHandler, CheckboxInputSize, CheckboxValue, FieldStatusPlacement, InputStatus,
    InputStatusType, ListDensity, ListItemAlign, NodeContent, theme,
};
use nsh_core::{WebElement, element::Settles, prelude::*};
use std::collections::BTreeSet;

/// Synchronous callback invoked with the next selected values in collection mode.
pub type CheckboxListChangeHandler = SyncCallbackProp<Vec<SharedString>>;
/// Async action invoked after onChange in collection mode.
pub type CheckboxListChangeAction = CallbackProp<Vec<SharedString>, Settles>;

field_props!(CheckboxListProps {
    /// Selected item values. When provided, the list runs in collection mode.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Called with the updated values array when an item is toggled in collection mode.
    pub on_change: Prop<Option<CheckboxListChangeHandler>>,
    /// Async action run after onChange; shows a spinner on the toggled item while pending.
    pub change_action: Prop<Option<CheckboxListChangeAction>>,
    /// Row spacing density. Defaults to balanced.
    #[prop(default)]
    pub density: Prop<ListDensity>,
    /// Draw dividers between items.
    #[prop(default)]
    pub has_dividers: Prop<bool>,
    /// Reason shown on hover and exposed to assistive tech while the group is disabled.
    pub disabled_message: Prop<Option<SharedString>>,
    /// Prevent changes at full opacity without dimming.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// CheckboxListItem rows.
    pub children: Prop<Children>,
});

#[derive(Clone, Copy)]
struct CheckboxListState {
    controlled_values: Prop<Option<Vec<SharedString>>>,
    optimistic_values: Signal<Option<Vec<SharedString>>>,
    loading_values: Signal<BTreeSet<String>>,
    on_change: Prop<Option<CheckboxListChangeHandler>>,
    change_action: Prop<Option<CheckboxListChangeAction>>,
    density: Prop<ListDensity>,
    is_disabled: Prop<bool>,
    disabled_message: Prop<Option<SharedString>>,
    is_read_only: Prop<bool>,
    is_invalid: Memo<bool>,
    owner: Owner,
}

enum ResolvedMode {
    Collection(Vec<SharedString>),
    Standalone,
}

impl CheckboxListState {
    fn mode(self) -> ResolvedMode {
        match self.controlled_values.get() {
            Some(controlled) => ResolvedMode::Collection(
                self.optimistic_values.get().unwrap_or(controlled),
            ),
            None => ResolvedMode::Standalone,
        }
    }

    fn is_collection_mode(self) -> bool {
        self.controlled_values.get().is_some()
    }

    fn is_item_loading(self, value: &str) -> bool {
        self.loading_values.with(|set| set.contains(value))
    }

    fn is_item_checked(self, value: &str) -> bool {
        match self.mode() {
            ResolvedMode::Collection(values) => values.iter().any(|v| v.as_ref() == value),
            ResolvedMode::Standalone => false,
        }
    }

    fn toggle_collection_value(self, item_value: SharedString) {
        if self.is_item_loading(&item_value) {
            return;
        }
        let current = match self.controlled_values.get_untracked() {
            Some(controlled) => self.optimistic_values.get_untracked().unwrap_or(controlled),
            None => return,
        };
        let mut next = current.clone();
        if let Some(pos) = next.iter().position(|v| v == &item_value) {
            next.remove(pos);
        } else {
            next.push(item_value.clone());
        }

        let on_change = self.on_change.get_untracked();
        let change_action = self.change_action.get_untracked();
        let next_for_change = next.clone();
        let next_for_action = next.clone();

        self.owner.run(move || {
            spawn(async move {
                if let Some(handler) = on_change {
                    if let Err(err) = handler.call(next_for_change).await {
                        eprintln!("CheckboxList onChange: {err}");
                    }
                }
                if let Some(action) = change_action {
                    let key = item_value.to_string();
                    self.optimistic_values.set(Some(next_for_action.clone()));
                    self.loading_values.update(|set| {
                        set.insert(key.clone());
                    });
                    let result = action.call(next_for_action).await;
                    if let Err(err) = result {
                        eprintln!("CheckboxList changeAction: {err}");
                    }
                    let empty_after = {
                        let mut empty = false;
                        self.loading_values.update(|set| {
                            set.remove(&key);
                            empty = set.is_empty();
                        });
                        empty
                    };
                    if empty_after {
                        self.optimistic_values.set(None);
                    }
                }
            });
        });
    }
}

/// Multi-select checkbox list composing Field and List.
#[component]
pub fn CheckboxList(props: CheckboxListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let mut field = props.field();
    field.placement = Prop::bind(move || match props.status_variant.get() {
        FieldStatusPlacement::Tooltip => FieldStatusPlacement::Tooltip,
        _ => FieldStatusPlacement::Detached,
    });
    let is_invalid = computed(move || field.invalid());
    let state = CheckboxListState {
        controlled_values: props.value,
        optimistic_values: signal(None),
        loading_values: signal(BTreeSet::new()),
        on_change: props.on_change,
        change_action: props.change_action,
        density: props.density,
        is_disabled: props.is_disabled,
        disabled_message: props.disabled_message,
        is_read_only: props.is_read_only,
        is_invalid,
        owner: Owner::current(),
    };
    provide_context(state);
    super::list::provide_list_spacing(props.density);

    let root = element_ref();
    let group = view()
        .element_ref(&root)
        .role(AccessibilityRole::Group)
        .label(move || field.name())
        .optional_accessibility_description(move || {
            field.description(props.disabled_message.get(), props.is_read_only.get())
        })
        .accessibility_state(move || AccessibilityState {
            invalid: is_invalid.get(),
            ..AccessibilityState::default()
        })
        .disabled(props.is_disabled)
        .tooltip(super::field::tip(move || {
            props
                .disabled_message
                .get()
                .filter(|_| props.is_disabled.get())
                .unwrap_or_default()
        }))
        .child(
            view()
                .role(AccessibilityRole::List)
                .web_element(WebElement::Ul)
                .children_each(props.children, move |child, at| {
                    view()
                        .web_element(WebElement::Li)
                        .border_b(move || {
                            px(if props.has_dividers.get() && !at.is_last() {
                                1.0
                            } else {
                                0.0
                            })
                        })
                        .border_b_color(theme::border)
                        .child(child)
                }),
        );

    field.wrap(
        group,
        move || root.focus(),
        None,
        FieldLabelIds::default(),
        cx.__host(),
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxListItemProps {
    /// Primary label for the option.
    pub label: Prop<NodeContent>,
    /// Identity value used in collection mode.
    pub value: Prop<Option<SharedString>>,
    /// Supporting description below the label.
    pub description: Prop<Option<NodeContent>>,
    /// Trailing content rendered after the label.
    pub end_content: Prop<Option<NodeContent>>,
    /// Explicit accessible name for the checkbox control.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Alignment of leading and trailing content against the label.
    #[prop(default)]
    pub align: Prop<ListItemAlign>,
    /// Disable this item individually.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Show a loading spinner inside this item's checkbox and block toggling.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Direct checked state for standalone mode.
    pub is_checked: Prop<Option<CheckboxValue>>,
    /// Direct check handler for standalone mode.
    pub on_check: Prop<Option<SyncCallbackProp<bool>>>,
    /// Optional click handler invoked when the item is activated.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
}

/// A checkbox row for CheckboxList (collection or standalone) or List.
#[component]
pub fn CheckboxListItem(props: CheckboxListItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let list_ctx = use_context::<CheckboxListState>();
    let list_density = move || {
        list_ctx
            .map(|ctx| ctx.density.get())
            .unwrap_or_else(super::list::current_list_density)
    };
    let checkbox_size = move || {
        if list_density() == ListDensity::Compact {
            CheckboxInputSize::Sm
        } else {
            CheckboxInputSize::Md
        }
    };

    let effective_disabled =
        move || props.is_disabled.get() || list_ctx.is_some_and(|ctx| ctx.is_disabled.get());
    let effective_read_only = move || list_ctx.is_some_and(|ctx| ctx.is_read_only.get());
    let is_busy = move || {
        props.is_loading.get()
            || list_ctx.is_some_and(|ctx| {
                props
                    .value
                    .get()
                    .is_some_and(|v| ctx.is_item_loading(&v))
            })
    };

    let resolved_checked = move || {
        if let Some(ctx) = list_ctx
            && ctx.is_collection_mode()
        {
            return props
                .value
                .get()
                .is_some_and(|v| ctx.is_item_checked(&v))
                .into();
        }
        props.is_checked.get().unwrap_or(CheckboxValue::Unchecked)
    };

    let checkbox_label = move || -> SharedString {
        if let Some(explicit) = props.accessibility_label.get() {
            return explicit;
        }
        if let Some(scalar) = super::text::scalar_text(&props.label.get()) {
            return scalar.into();
        }
        let plain = props.label.get().plain_text();
        if !plain.is_empty() {
            plain.into()
        } else {
            super::field::local("Checkbox", "复选框").into()
        }
    };

    let item_description_text = move || {
        props
            .description
            .get()
            .map(|n| n.plain_text())
            .filter(|s| !s.is_empty())
            .map(SharedString::from)
    };

    let handle_toggle = move || {
        if effective_disabled() || effective_read_only() || is_busy() {
            return;
        }
        if let Some(ctx) = list_ctx
            && ctx.is_collection_mode()
        {
            if let Some(v) = props.value.get_untracked() {
                ctx.toggle_collection_value(v);
            }
            return;
        }
        let next = resolved_checked().next_checked();
        if let Some(handler) = props.on_check.get_untracked() {
            let job = handler.call(next);
            spawn(async move {
                if let Err(err) = job.await {
                    eprintln!("CheckboxListItem onCheck: {err}");
                }
            });
        }
    };

    let dispatch_click = move |press: PressEvent| {
        if let Some(handler) = props.click_handler.get_untracked() {
            let event = ButtonClickEvent::new(press);
            let job = event.dispatch_to(&handler);
            spawn(async move {
                if let Err(err) = job.await {
                    eprintln!("CheckboxListItem onClick: {err}");
                }
            });
        }
    };

    let is_checked_row = move || {
        resolved_checked() == CheckboxValue::Checked
            && !effective_disabled()
            && !effective_read_only()
    };

    let interactive_row = move || {
        !effective_disabled()
            && (!effective_read_only()
                && (list_ctx.is_some() || props.on_check.get().is_some())
                || props.click_handler.get().is_some())
    };

    let checkbox = NodeContent::new(move || {
        crate::checkbox_input(checkbox_label)
            .is_label_hidden(true)
            .value(resolved_checked)
            .size(checkbox_size)
            .is_disabled(effective_disabled)
            .is_read_only(effective_read_only)
            .is_loading(is_busy)
            .description(item_description_text)
            .disabled_message(move || {
                list_ctx.and_then(|ctx| {
                    if ctx.is_disabled.get() {
                        ctx.disabled_message.get()
                    } else {
                        None
                    }
                })
            })
            .status(move || {
                list_ctx
                    .filter(|ctx| ctx.is_invalid.get())
                    .map(|_| InputStatus {
                        r#type: InputStatusType::Error,
                        message: None,
                    })
            })
            .on_change(Some(CheckboxChangeHandler::new(move |_, _| {
                handle_toggle();
            })))
            .into_element()
    });

    let host = cx.__host();
    view()
        .rounded(px(6.))
        .bg(move || {
            if is_checked_row() {
                theme::adaptive("astryx-accent-muted", theme::neutral())
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .style_when(interactive_row, |s| s.cursor_pointer())
        .accessibility_state(move || AccessibilityState {
            busy: is_busy(),
            ..AccessibilityState::default()
        })
        .on_press(move |press: &PressEvent| {
            if effective_disabled() {
                return;
            }
            dispatch_click(*press);
            handle_toggle();
        })
        .child(
            crate::list_item(NodeContent::forward(props.label, host))
                .description(move || {
                    props
                        .description
                        .get()
                        .map(|content| content.with_host(host))
                        .unwrap_or_default()
                })
                .start_content(Some(checkbox))
                .end_content(NodeContent::forward_opt(props.end_content, host))
                .align(props.align)
                .is_disabled(effective_disabled),
        )
}

impl CheckboxListItemElement {
    /// Convenience for a Rust click handler without inspecting the event.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(move |_| handler()))
    }
}
