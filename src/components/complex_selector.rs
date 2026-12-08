use super::{callback::UiCommand, collection_focus, control_ref::ControlRef, field::local};
use crate::{
    FieldSize, FieldStatusInput, FieldStatusPlacement, IconSize, InputStatus, LayerPlacement,
    NodeContent, PopoverChildren, PopoverRole, SpinnerSize, theme,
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
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
    #[prop(default)]
    pub is_open_controlled: Prop<Option<bool>>,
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
    let trigger_control = move || {
        if let Some(custom) = props.custom_trigger.get() {
            return custom.render(host, "customTrigger").into_element();
        }
        let variant = props.variant.get();
        let height = props.size.get().height();
        let disabled = props.is_disabled.get();
        let tip_text = move || {
            if props.is_disabled.get() {
                props.disabled_message.get().unwrap_or_default()
            } else {
                SharedString::default()
            }
        };

        view()
            .w_full()
            .h(height)
            .px(px(12.))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .rounded(px(8.))
            .text_color(theme::foreground)
            .style_with(move |s| {
                let s = match variant {
                    ComplexSelectorVariant::Input => s
                        .bg(theme::surface())
                        .border(px(1.))
                        .border_color(theme::border()),
                    ComplexSelectorVariant::Secondary => s.bg(theme::neutral()),
                    ComplexSelectorVariant::Ghost => s,
                };
                if disabled { s.opacity(0.5) } else { s }
            })
            .disabled(disabled)
            .focusable(!disabled)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
            .role(AccessibilityRole::Combobox)
            .label(props.label)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(is_open.get()),
                busy: props.is_loading.get(),
                disabled,
                ..Default::default()
            })
            .tooltip(super::field::tip(tip_text))
            .on_press(move || set_open(!is_open.get_untracked()))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .child(dynamic(move || {
                        props.start_icon.get().map(|ic| ic.render(host, "startIcon"))
                    }))
                    .child(dynamic(move || {
                        if let Some(lbl) = props.trigger_label.get() {
                            lbl.render(host, "triggerLabel").into_element()
                        } else if let Some(ph) = props.placeholder.get() {
                            view()
                                .text_color(theme::secondary_foreground)
                                .child(ph.render(host, "placeholder"))
                                .into_element()
                        } else {
                            text(local("Select...", "请选择..."))
                                .text_size(px(14.))
                                .text_color(theme::secondary_foreground)
                                .into_element()
                        }
                    })),
            )
            .child(dynamic(move || {
                if props.is_loading.get() {
                    crate::spinner().size(SpinnerSize::Sm).into_element()
                } else {
                    crate::icon("chevronDown").size(IconSize::Xsm).into_element()
                }
            }))
            .into_element()
    };

    let pop = move || {
        crate::popover()
            .is_open(move || Some(is_open.get()))
            .is_enabled(false)
            .on_open_change(move |next: &bool| set_open(*next))
            .placement(props.placement)
            .role(PopoverRole::Dialog)
            .label(move || Some(props.label.get()))
            .trigger(Some(NodeContent::new(trigger_control)))
            .children(Some(PopoverChildren::from(NodeContent::new(move || {
                view()
                    .p(px(12.))
                    .min_w(px(220.))
                    .text_color(theme::foreground)
                    .child(dynamic(move || {
                        props.content.get().map(|c| c.render(host, "content"))
                    }))
            }))))
    };

    dynamic(move || {
        if props.custom_trigger.get().is_some() {
            return pop().into_element();
        }
        let default_placement = match props.variant.get() {
            ComplexSelectorVariant::Input => FieldStatusPlacement::Attached,
            ComplexSelectorVariant::Secondary | ComplexSelectorVariant::Ghost => {
                FieldStatusPlacement::Detached
            }
        };
        crate::field(props.label)
            .description(props.description)
            .is_label_hidden(props.is_label_hidden)
            .is_optional(props.is_optional)
            .is_required(props.is_required)
            .is_disabled(props.is_disabled)
            .label_tooltip(props.label_tooltip)
            .width(props.width)
            .status(move || {
                props.status.get().map(|s| FieldStatusInput {
                    r#type: s.r#type,
                    message: s.message,
                    message_id: None,
                })
            })
            .status_variant(move || props.status_variant.get().unwrap_or(default_placement))
            .children(NodeContent::new(pop))
            .into_element()
    })
}
