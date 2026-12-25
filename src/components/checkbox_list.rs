//! Multi-select checkbox list supporting collection mode with per-item async loading
//! and standalone item mode.
use super::{
    button::{ButtonClickEvent, ButtonClickHandler},
    callback::{CallbackProp, SyncCallbackProp},
    checkbox::{CheckboxRowInteraction, render_row_checkbox},
    field::{FieldParts, field_props, local, marker, tip},
    interaction::{self, FocusRingTone},
};
use crate::{
    CheckboxChangeHandler, CheckboxInputProps, CheckboxInputSize, CheckboxValue,
    FieldStatusPlacement, InputStatus, InputStatusType, ListDensity, ListItemAlign, NodeContent,
    theme,
};
use nsh_core::{
    LineHeight, NodeId, WebElement,
    element::{Settles, StyleRefinement},
    prelude::*,
};
use std::collections::BTreeSet;

fn group_tip_button(
    label: impl Fn() -> SharedString + Copy + 'static,
    message: impl Fn() -> SharedString + Copy + 'static,
    icon_name: impl Fn() -> &'static str + Copy + 'static,
    hidden: Prop<bool>,
) -> impl IntoElement {
    let shown = signal(false);
    let tooltip = tip(message)
        .open(move || Some(shown.get()))
        .on_open_change(move |event: &nsh_base::TooltipEvent| {
            if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                shown.set(*open);
            }
        });
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .cursor_pointer()
        .rounded(theme::radius_inner)
        .items_center()
        .justify_center()
        .label(label)
        .accessibility_description(message)
        .on_press(move || shown.set(!shown.get_untracked()))
        .tooltip(tooltip)
        .style_with(move |style: StyleRefinement| {
            if hidden.get() {
                style
                    .absolute()
                    .w(px(1.))
                    .h(px(1.))
                    .overflow_hidden()
                    .opacity(0.)
            } else {
                style
            }
        })
        .focus_visible(move |s| {
            let s = interaction::focus_ring_style(s, FocusRingTone::Accent);
            if hidden.get() {
                s.relative().w(Length::Auto).h(Length::Auto).opacity(1.)
            } else {
                s
            }
        })
        .child(dynamic(move || {
            crate::icon(icon_name()).size(crate::IconSize::Sm)
        }))
}

/// Non-interactive group field wrapper shared by `CheckboxList`, `RadioList`, and `Slider`.
///
/// Renders group label and description as plain text (never `role="button"`), pairs any
/// `labelTooltip` with a focusable `cursor: pointer` info button, formats optional/required
/// suffixes with U+2219 in 12px regular secondary color, and preserves `FormLayout` beside
/// layout and detached/tooltip validation feedback without modifying `field.rs`.
pub(super) fn wrap_group_field(
    field: FieldParts,
    control: impl IntoElement,
    host: NodeId,
) -> impl IntoElement {
    let hide_label = move |style: StyleRefinement| {
        if field.hidden.get() {
            style
                .absolute()
                .w(px(1.))
                .h(px(1.))
                .overflow_hidden()
                .opacity(0.)
        } else {
            style
        }
    };
    let suffix = move || marker(field.optional.get(), field.required.get(), field.form);
    let label_color = move || {
        if field.disabled.get() {
            theme::text_disabled()
        } else {
            theme::secondary_foreground()
        }
    };
    let label_block = view()
        .gap(move || px(if field.hidden.get() { 0. } else { 2. }))
        .mb(move || px(if field.hidden.get() { 0. } else { 4. }))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .style_with(hide_label)
                        .child(
                            text(field.label)
                                .text_color(label_color)
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(when(
                            move || !suffix().is_empty(),
                            move || {
                                text(move || format!("∙ {}", suffix()))
                                    .text_color(theme::secondary_foreground)
                                    .text_size(px(12.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .font_weight(FontWeight::NORMAL)
                            },
                        )),
                )
                .child(when(
                    move || field.help.get().is_some_and(|s| !s.is_empty()),
                    move || {
                        group_tip_button(
                            move || {
                                format!("{} {}", local("About", "关于"), field.label.get()).into()
                            },
                            move || field.help.get().unwrap_or_default(),
                            || "info",
                            field.hidden,
                        )
                    },
                ))
                .child(when(
                    move || {
                        !field.message().is_empty()
                            && field.placement.get() == FieldStatusPlacement::Tooltip
                    },
                    move || {
                        group_tip_button(
                            move || field.message(),
                            move || field.message(),
                            move || {
                                field.status.get().map_or("info", |s| match s.r#type {
                                    InputStatusType::Error => "error",
                                    InputStatusType::Success => "success",
                                    InputStatusType::Warning => "warning",
                                })
                            },
                            field.hidden,
                        )
                    },
                )),
        )
        .child(when(
            move || field.description.get().is_some_and(|s| !s.is_empty()),
            move || {
                text(move || field.description.get().unwrap_or_default())
                    .min_w(px(0.))
                    .max_w(relative(1.))
                    .flex_shrink(1_f32)
                    .style_with(hide_label)
                    .text_color(theme::secondary_foreground)
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .font_weight(FontWeight::NORMAL)
            },
        ));

    let beside = move || field.form.is_some_and(|form| form.beside()) && !field.hidden.get();
    let label_slot = if let Some(form) = field.form {
        view()
            .style_when(beside, |s| s.min_w(move || form.label_width()).pt(px(5.)))
            .child(
                view()
                    .self_start()
                    .on_layout(form.observe_label(host))
                    .child(label_block),
            )
            .into_element()
    } else {
        label_block.into_element()
    };

    let message = move || field.message();
    let in_group = use_context::<super::input_group::InputGroupState>().is_some();
    view()
        .app_class(move || {
            let extra =
                in_group.then_some("first:rounded-s-lg last:rounded-e-lg -ms-[1px] first:ms-0");
            match (field.container_class.get(), extra) {
                (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                (Some(c), None) => Some(c),
                (None, Some(e)) => Some(e.into()),
                (None, None) => None,
            }
        })
        .inline_style(field.container_style)
        .min_w(px(0.))
        .style_when(
            move || in_group && field.width.get().is_none(),
            |s| s.flex_1().overflow_hidden(),
        )
        .style_when(
            move || in_group && field.width.get().is_some(),
            |s| s.flex_shrink(1.0_f32).overflow_hidden(),
        )
        .w(move || field.width.get().map_or(Length::Auto, Length::from))
        .style_when(beside, |s| s.flex_row().gap(px(16.)))
        .child(label_slot)
        .child(
            view()
                .min_w(px(0.))
                .style_when(beside, |s| s.flex_1())
                .child(control)
                .child(when(
                    move || {
                        !message().is_empty()
                            && field.placement.get() != FieldStatusPlacement::Tooltip
                    },
                    move || {
                        view()
                            .mt(move || {
                                px(if field.placement.get() == FieldStatusPlacement::Detached {
                                    4.
                                } else {
                                    0.
                                })
                            })
                            .rounded(theme::radius_inner)
                            .p(px(6.))
                            .bg(move || {
                                field.status.get().map_or_else(theme::surface, |s| {
                                    theme::input_status_colors(s.r#type).0
                                })
                            })
                            .accessibility_live_region(move || {
                                if field.invalid() {
                                    nsh_core::LiveRegion::Assertive
                                } else {
                                    nsh_core::LiveRegion::Polite
                                }
                            })
                            .child(
                                text(message)
                                    .text_size(px(12.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .text_color(move || field.status_color()),
                            )
                    },
                )),
        )
}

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

    let group = view()
        .role(AccessibilityRole::Group)
        .label(move || field.name())
        .optional_accessibility_description(move || {
            let base = field.description(None, props.is_read_only.get());
            interaction::disabled_accessibility_description(
                props.is_disabled.get(),
                props.disabled_message.get(),
                base,
            )
        })
        .accessibility_state(move || AccessibilityState {
            invalid: is_invalid.get(),
            ..AccessibilityState::default()
        })
        .tooltip(tip(move || {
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

    wrap_group_field(field, group, cx.__host())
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

fn selected_row_fill() -> AdaptiveColor {
    theme::accent_muted()
}

/// A checkbox row for CheckboxList (collection or standalone) or List.
#[component]
pub fn CheckboxListItem(props: CheckboxListItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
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
            local("Checkbox", "复选框").into()
        }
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

    let row_hovered = signal(false);
    let row_pressed = signal(false);
    let checkbox_handle = stored(None::<ElementRef>);
    let has_description = move || {
        props
            .description
            .get()
            .is_some_and(|n| !matches!(n, NodeContent::Empty | NodeContent::Bool(_)))
    };
    let item_description = computed(move || {
        props
            .description
            .get()
            .map(|n| n.plain_text())
            .filter(|s| !s.is_empty())
            .map(SharedString::from)
    });
    let on_activate_row: std::rc::Rc<dyn Fn(PressEvent)> =
        std::rc::Rc::new(move |press: PressEvent| {
            dispatch_click(press);
            handle_toggle();
        });

    let row_binding = CheckboxRowInteraction {
        hovered: row_hovered,
        pressed: row_pressed,
        item_description,
        on_activate: Some(on_activate_row.clone()),
        suppress_disabled_opacity: true,
    };

    let checkbox_props = CheckboxInputProps {
        label: Prop::bind(checkbox_label),
        value: Prop::bind(resolved_checked),
        is_label_hidden: Prop::from(true),
        description: Prop::default(),
        on_change: Prop::from(Some(CheckboxChangeHandler::new(move |_, _| {
            handle_toggle();
        }))),
        change_action: Prop::default(),
        is_loading: Prop::bind(is_busy),
        is_disabled: Prop::bind(effective_disabled),
        html_name: Prop::default(),
        disabled_message: Prop::bind(move || {
            list_ctx.and_then(|ctx| {
                if ctx.is_disabled.get() {
                    ctx.disabled_message.get()
                } else {
                    None
                }
            })
        }),
        is_read_only: Prop::bind(effective_read_only),
        is_optional: Prop::default(),
        is_required: Prop::default(),
        width: Prop::default(),
        size: Prop::bind(checkbox_size),
        on_focus: Prop::default(),
        on_blur: Prop::default(),
        label_icon: Prop::default(),
        status: Prop::bind(move || {
            list_ctx
                .filter(|ctx| ctx.is_invalid.get())
                .map(|_| InputStatus {
                    r#type: InputStatusType::Error,
                    message: None,
                })
        }),
    };
    let checkbox = render_row_checkbox(checkbox_props, cx, row_binding, |el| {
        checkbox_handle.replace(Some(el));
    });

    let host = cx.__host();
    let row_bg = move || {
        let base = if is_checked_row() {
            selected_row_fill()
        } else {
            AdaptiveColor::TRANSPARENT
        };
        if !interactive_row() {
            base
        } else if row_pressed.get() {
            theme::button_pressed(base)
        } else if row_hovered.get() {
            theme::button_hover(base)
        } else {
            base
        }
    };
    let row_block_padding = move || {
        px(match list_density() {
            ListDensity::Compact => 4.0,
            ListDensity::Balanced => 8.0,
            ListDensity::Spacious => 12.0,
        })
    };
    let row_inline_padding = move || {
        px(match list_density() {
            ListDensity::Spacious => 12.0,
            ListDensity::Compact | ListDensity::Balanced => 8.0,
        })
    };

    let row = interaction::non_button_pointer_activate(
        view(),
        effective_disabled,
        move |press: &PressEvent| {
            if let Some(el) = checkbox_handle.get() {
                el.focus();
            }
            on_activate_row(*press);
        },
    );
    let forwarded_label = NodeContent::forward(props.label, host);
    interaction::interactive_cursor(row, interactive_row)
        .flex_row()
        .items_center()
        .style_when(
            move || props.align.get() == ListItemAlign::Start,
            |s| s.items_start(),
        )
        .style_when(
            move || props.align.get() == ListItemAlign::FirstLine,
            |s| s.items_baseline(),
        )
        .gap(px(8.))
        .px(row_inline_padding)
        .py(row_block_padding)
        .rounded(theme::radius_element())
        .style_with(|s| {
            theme::transition_colors(
                s,
                theme::MotionSpec::new(theme::DURATION_FAST_MIN, theme::EASE_STANDARD),
            )
        })
        .bg(row_bg)
        .text_color(theme::foreground)
        .style_when(effective_disabled, |s| s.opacity(0.5))
        .accessibility_state(move || AccessibilityState {
            busy: is_busy(),
            ..AccessibilityState::default()
        })
        .on_mouse_enter(move |_: &nsh_core::MouseEvent| row_hovered.set(true))
        .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
            row_hovered.set(false);
            row_pressed.set(false);
        })
        .on_press_down(move || {
            if interactive_row() {
                row_pressed.set(true);
            }
        })
        .on_press_up(move || row_pressed.set(false))
        .child(view().flex_shrink_0().child(checkbox))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(
                    view()
                        .text_size(px(14.))
                        .line_height(LineHeight::Points(px(20.)))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(theme::foreground)
                        .child(dynamic(move || forwarded_label().render(host, "label"))),
                )
                .child(when(has_description, move || {
                    view()
                        .accessibility_elements_hidden(true)
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(20.)))
                        .text_color(move || {
                            if is_checked_row() {
                                theme::secondary_foreground_elevated()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .child(dynamic(move || {
                            props
                                .description
                                .get()
                                .map(|content| content.render(host, "description"))
                        }))
                })),
        )
        .child(when(
            move || props.end_content.get().is_some(),
            move || {
                NodeContent::place(props.end_content, host, "endContent", |slot| {
                    slot.flex_shrink_0().items_center().justify_center()
                })
            },
        ))
}

impl CheckboxListItemElement {
    /// Convenience for a Rust click handler without inspecting the event.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(move |_| handler()))
    }
}
