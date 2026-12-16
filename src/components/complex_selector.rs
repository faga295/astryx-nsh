use super::{
    callback::UiCommand,
    collection_focus,
    control_ref::ControlRef,
    field::{
        FieldParts, accent_muted, control_border, control_foreground, control_surface,
        effective_rtl, hover_inset_ring_color, inline_row, local, secondary_icon_slot,
        status_border_color, tip,
    },
    field_status::{AttachedStatusOverlap, FieldStatusVariant, field_status},
    interaction::{self, DisabledTabStop, FocusRingTone},
    search_groups::{has_inline_status_icon, inline_status_indicator, trigger_chevron},
};
use crate::{
    FieldSize, FieldStatusInput, FieldStatusPlacement, InputStatus, InputStatusType,
    LayerAlignment, LayerPlacement, NodeContent, PopoverChildren, PopoverRole, SpinnerSize, theme,
};
use nsh_core::prelude::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ComplexSelectorVariant {
    #[default]
    Input,
    Secondary,
    Ghost,
}

#[derive(Clone, Copy)]
enum PanelCommand {
    Open,
    Close,
    Toggle,
}

/// Imperative open/close handle for ComplexSelector.
#[class(interface)]
pub struct ComplexSelectorHandle {
    sender: UiCommand<PanelCommand>,
    open: Arc<AtomicBool>,
}

#[class]
impl ComplexSelectorHandle {
    pub fn open(&self) {
        self.sender.send(PanelCommand::Open);
    }

    pub fn close(&self) {
        self.sender.send(PanelCommand::Close);
    }

    pub fn toggle(&self) {
        self.sender.send(PanelCommand::Toggle);
    }

    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ComplexSelectorProps {
    pub label: Prop<SharedString>,
    pub trigger_label: Prop<Option<NodeContent>>,
    pub placeholder: Prop<Option<NodeContent>>,
    pub content: Prop<Option<NodeContent>>,
    pub custom_trigger: Prop<Option<NodeContent>>,
    pub handle_ref: Prop<Option<ControlRef<ComplexSelectorHandle>>>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    pub description: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_optional: Prop<bool>,
    #[prop(default)]
    pub is_required: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_loading: Prop<bool>,
    pub status: Prop<Option<InputStatus>>,
    pub status_variant: Prop<Option<FieldStatusPlacement>>,
    pub label_tooltip: Prop<Option<SharedString>>,
    #[prop(default)]
    pub size: Prop<FieldSize>,
    #[prop(default)]
    pub variant: Prop<ComplexSelectorVariant>,
    pub start_icon: Prop<Option<NodeContent>>,
    pub width: Prop<Option<DefiniteLength>>,
    pub control_class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub control_style: Prop<nsh_core::element::Style>,
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
    #[prop(default)]
    pub alignment: Prop<LayerAlignment>,
    #[prop(default)]
    pub is_open_controlled: Prop<Option<bool>>,
    #[doc(hidden)]
    #[prop(default, rename = "__contentId")]
    pub content_id: Prop<Option<SharedString>>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum ComplexSelectorEvent {
    #[args(event)]
    OpenChange(bool),
}

/// Field-integrated selector shell opening a custom dialog popover surface with an imperative handle.
#[component]
pub fn ComplexSelector(
    props: ComplexSelectorProps,
    cx: Scope<ComplexSelectorEvent>,
) -> impl IntoElement {
    let internal_open = signal(false);
    let is_open = computed(move || {
        if props.is_disabled.get() {
            return false;
        }
        props
            .is_open_controlled
            .get()
            .unwrap_or_else(|| internal_open.get())
    });

    let open_flag = Arc::new(AtomicBool::new(false));
    {
        let f = open_flag.clone();
        effect(move || {
            f.store(is_open.get(), Ordering::Relaxed);
        });
    }

    let set_open = move |next: bool| {
        if next && props.is_disabled.get_untracked() {
            return;
        }
        if next == is_open.get_untracked() {
            return;
        }
        if props.is_open_controlled.get_untracked().is_none() {
            internal_open.set(next);
        }
        cx.emit(ComplexSelectorEvent::OpenChange(next));
    };

    let sender = UiCommand::new(move |cmd| match cmd {
        PanelCommand::Open => set_open(true),
        PanelCommand::Close => set_open(false),
        PanelCommand::Toggle => set_open(!is_open.get_untracked()),
    });

    let flag_for_handle = open_flag.clone();
    ControlRef::install(props.handle_ref, move || ComplexSelectorHandle {
        sender: sender.clone(),
        open: flag_for_handle.clone(),
    });

    let focused = signal(false);
    effect(move || {
        if !focused.get() || props.is_disabled.get() {
            return;
        }
        collection_focus::bind("down", move || set_open(true));
    });

    let host = cx.__host();
    let default_placement = move || match props.variant.get() {
        ComplexSelectorVariant::Input => FieldStatusPlacement::Attached,
        ComplexSelectorVariant::Secondary | ComplexSelectorVariant::Ghost => {
            FieldStatusPlacement::Detached
        }
    };
    let effective_placement =
        move || props.status_variant.get().unwrap_or_else(default_placement);
    let field_parts = FieldParts {
        form: super::form_layout::defaults(),
        label: props.label,
        description: props.description,
        hidden: props.is_label_hidden,
        optional: props.is_optional,
        required: props.is_required,
        disabled: props.is_disabled,
        help: props.label_tooltip,
        width: Prop::new(None),
        container_class: Prop::new(None),
        container_style: Prop::default(),
        status: props.status,
        placement: Prop::bind(effective_placement),
    };
    let show_status_icon = move || has_inline_status_icon(field_parts, false);
    let trigger_width = signal(px(0.));
    let popup_content = element_ref();
    let status_border = move || {
        props
            .status
            .get()
            .map_or_else(control_border, |s| status_border_color(s.r#type))
    };
    let is_input_variant = move || props.variant.get() == ComplexSelectorVariant::Input;
    let is_ghost_variant = move || props.variant.get() == ComplexSelectorVariant::Ghost;
    let trigger_fill = move || match props.variant.get() {
        ComplexSelectorVariant::Input => control_surface(),
        ComplexSelectorVariant::Secondary => theme::neutral(),
        ComplexSelectorVariant::Ghost => interaction::transparent_fill(),
    };
    let trigger_control = move || {
        if let Some(custom) = props.custom_trigger.get() {
            return custom.render(host, "customTrigger").into_element();
        }
        let disabled_fn = move || props.is_disabled.get();
        let enabled_fn = move || !props.is_disabled.get();
        let tip_text = move || {
            if props.is_disabled.get() {
                props.disabled_message.get().unwrap_or_default()
            } else {
                SharedString::default()
            }
        };

        let inner_button = interaction::guarded_press(
            interaction::apply_disabled_contract(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .min_h(move || {
                        let inset = if is_input_variant() { 2. } else { 0. };
                        px((props.size.get().height().0 - inset).max(16.))
                    })
                    .text_color(control_foreground)
                    .style_when(
                        move || !is_input_variant(),
                        |s| s.font_weight(FontWeight::MEDIUM),
                    )
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .focus_visible(move |s| {
                        if is_input_variant() {
                            s
                        } else {
                            interaction::focus_ring_style(s, FocusRingTone::Accent)
                        }
                    })
                    .role(AccessibilityRole::Combobox)
                    .label(move || field_parts.name())
                    .accessibility_controls(move || Some(popup_content))
                    .optional_accessibility_description(move || {
                        let mut parts = Vec::new();
                        if let Some(desc) =
                            field_parts.description(props.disabled_message.get(), false)
                        {
                            parts.push(desc.to_string());
                        }
                        if props.is_required.get()
                            && !props.is_optional.get()
                            && !parts.iter().any(|p| p.contains("Required") || p.contains("必填"))
                        {
                            parts.push(local("Required", "必填").to_owned());
                        }
                        (!parts.is_empty()).then(|| SharedString::from(parts.join(". ")))
                    })
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(is_open.get()),
                        has_popup: true,
                        busy: props.is_loading.get(),
                        invalid: props
                            .status
                            .get()
                            .is_some_and(|s| s.r#type == InputStatusType::Error),
                        ..Default::default()
                    })
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.))
                            .style_with(move |s| inline_row(s, effective_rtl()))
                            .items_center()
                            .gap(px(8.))
                            .child(when(
                                move || props.start_icon.get().is_some(),
                                move || {
                                    secondary_icon_slot()
                                        .content(props.start_icon)
                                        .host(host)
                                        .key_name("startIcon")
                                },
                            ))
                            .child(view().flex_1().min_w(px(0.)).child(dynamic(move || {
                                if let Some(lbl) = props.trigger_label.get() {
                                    lbl.render(host, "triggerLabel").into_element()
                                } else if let Some(ph) = props.placeholder.get() {
                                    view()
                                        .text_color(theme::secondary_foreground)
                                        .child(ph.render(host, "placeholder"))
                                        .into_element()
                                } else {
                                    text(local("Select...", "请选择..."))
                                        .truncate()
                                        .text_size(px(14.))
                                        .text_color(theme::secondary_foreground)
                                        .into_element()
                                }
                            }))),
                    ),
                disabled_fn,
                DisabledTabStop::Focusable,
            ),
            disabled_fn,
            move |_| set_open(!is_open.get_untracked()),
        );

        interaction::non_button_pointer_activate(
            interaction::interactive_cursor(
                view()
                    .app_class(props.control_class_name)
                    .inline_style(props.control_style)
                    .on_layout(move |b: &Bounds<Points>| trigger_width.set(b.size.width))
                    .w(move || match props.width.get() {
                        Some(w) => Length::from(w),
                        None if is_ghost_variant() => Length::Auto,
                        None => Length::from(relative(1.)),
                    })
                    .style_when(
                        move || props.width.get().is_some() || is_ghost_variant(),
                        |s| s.self_start(),
                    )
                    .h(move || props.size.get().height())
                    .px(px(12.))
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .rounded(theme::radius_element)
                    .z_index(1)
                    .border(move || px(if is_input_variant() { 1. } else { 0. }))
                    .border_color(status_border)
                    .bg(trigger_fill)
                    .text_color(control_foreground)
                    .project_data("disabled", disabled_fn)
                    .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
                    .hover(move |s| {
                        if is_input_variant() {
                            s.inset_ring(move || {
                                if focused.get() || enabled_fn() {
                                    px(2.)
                                } else {
                                    px(0.)
                                }
                            })
                            .inset_ring_color(move || {
                                if focused.get() {
                                    accent_muted()
                                } else {
                                    hover_inset_ring_color(props.status.get())
                                }
                            })
                        } else {
                            s.bg(move || {
                                if enabled_fn() {
                                    theme::button_hover(trigger_fill())
                                } else {
                                    trigger_fill()
                                }
                            })
                        }
                    })
                    .active(move |s| {
                        if is_input_variant() {
                            s
                        } else {
                            s.bg(move || {
                                if enabled_fn() {
                                    theme::button_pressed(trigger_fill())
                                } else {
                                    trigger_fill()
                                }
                            })
                            .scale(move || {
                                if enabled_fn() && !is_open.get() && !reduce_motion() {
                                    interaction::PRESS_SCALE_FACTOR
                                } else {
                                    1.0
                                }
                            })
                        }
                    })
                    .focus_within(move |s| {
                        if is_input_variant() {
                            s.z_index(2)
                                .border_color(move || {
                                    if props.status.get().is_some() {
                                        status_border()
                                    } else {
                                        theme::accent()
                                    }
                                })
                                .inset_ring(px(2.))
                                .inset_ring_color(accent_muted)
                        } else {
                            s
                        }
                    })
                    .opacity(move || if disabled_fn() { 0.5_f32 } else { 1. })
                    .tooltip(tip(tip_text))
                    .child(inner_button)
                    .child(when(
                        move || props.is_loading.get(),
                        || crate::spinner().size(SpinnerSize::Sm),
                    ))
                    .child(inline_status_indicator(field_parts, false))
                    .child(when(
                        move || !show_status_icon(),
                        move || trigger_chevron(move || is_open.get()),
                    )),
                enabled_fn,
            ),
            disabled_fn,
            move |_| set_open(!is_open.get_untracked()),
        )
        .into_element()
    };

    let pop = move || {
        let mut pop_content = scroll()
            .element_ref(&popup_content)
            .max_h(move || px(480.0_f32.min((window().height.0 - 32.0).max(120.0))))
            .p(px(12.))
            .min_w(move || {
                let cap = (window().width.0 - 32.0).max(120.0);
                let w = trigger_width.get().0;
                if w > 0.0 {
                    px(w.min(cap))
                } else {
                    px(220.0_f32.min(cap))
                }
            })
            .text_color(theme::portal_foreground);
        if let Some(id) = props.content_id.get_untracked() {
            pop_content = pop_content.native_id(&id);
        }
        crate::popover()
            .is_open(move || Some(is_open.get()))
            .is_enabled(false)
            .on_open_change(move |next: &bool| set_open(*next))
            .placement(props.placement)
            .alignment(move || Some(props.alignment.get().align()))
            .role(PopoverRole::Dialog)
            .label(move || Some(props.label.get()))
            .trigger(Some(NodeContent::new(trigger_control)))
            .children(Some(PopoverChildren::from(NodeContent::new(move || {
                pop_content.clone().child(dynamic(move || {
                    props.content.get().map(|c| c.render(host, "content"))
                }))
            }))))
    };

    let overlap = computed(move || props.size.get().height().0 * 0.5);
    dynamic(move || {
        if props.custom_trigger.get().is_some() {
            return pop().into_element();
        }
        let local_attached_status =
            props.width.get().is_some() && effective_placement() == FieldStatusPlacement::Attached;
        let body = move || {
            if !local_attached_status {
                return pop().into_element();
            }
            provide_context(AttachedStatusOverlap(overlap));
            view()
                .w(move || props.width.get().map_or(Length::Auto, Length::from))
                .self_start()
                .min_w(px(0.))
                .z_index(0)
                .child(view().min_w(px(0.)).z_index(1).child(pop()))
                .child(view().min_w(px(0.)).z_index(-1).child(dynamic(move || {
                    let status = props.status.get()?;
                    let message = status.message.filter(|m| !m.is_empty())?;
                    Some(
                        field_status()
                            .status_type(status.r#type)
                            .message(message)
                            .variant(FieldStatusVariant::Attached),
                    )
                })))
                .into_element()
        };
        crate::field(props.label)
            .description(props.description)
            .is_label_hidden(props.is_label_hidden)
            .is_optional(props.is_optional)
            .is_required(props.is_required)
            .is_disabled(props.is_disabled)
            .label_tooltip(props.label_tooltip)
            .status(move || {
                if local_attached_status {
                    return None;
                }
                props.status.get().map(|s| FieldStatusInput {
                    r#type: s.r#type,
                    message: s.message,
                    message_id: None,
                })
            })
            .status_variant(effective_placement)
            .children(NodeContent::new(body))
            .into_element()
    })
}
