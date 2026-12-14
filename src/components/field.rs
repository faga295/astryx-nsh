//! Label, help and validation shared by Astryx form controls.
use super::icon::render_icon;
use crate::{InputStatus, InputStatusType, NodeContent, theme};
use nsh_core::{NodeId, element::StyleRefinement, prelude::*};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FieldStatusPlacement {
    #[default]
    Attached,
    Detached,
    Tooltip,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FieldSize {
    Sm,
    #[default]
    Md,
    Lg,
}
impl FieldSize {
    pub(crate) fn height(self) -> Points {
        px(match self {
            Self::Sm => 28.,
            Self::Md => 32.,
            Self::Lg => 36.,
        })
    }
}

// Rust and TSX consumers may import either the common input types or the
// upstream component-specific names, which share their representation.
macro_rules! form_type_aliases {
    ($( $name:ident = $target:ident ),+ $(,)?) => {
        $( pub type $name = crate::$target; )+
        pub(super) fn declare_form_aliases(types: &mut nsh_core::element::TsTypes) {
            $( types.declare(stringify!($name), |_| concat!(
                "export type ", stringify!($name), " = ", stringify!($target), ";"
            ).into()); )+
        }
    };
}
form_type_aliases! {
    FieldStatusType = InputStatusType,
    InputSize = FieldSize,
    EntryEnterKeyHint = EnterKeyHint,
    InputMode = EntryInputMode,
    AutoCapitalize = EntryCapitalize,
    SelectorPresentation = PopoverPresentation,
    PowerSearchPresentation = PopoverPresentation,
    TokenizerPresentation = PopoverPresentation,
    TypeaheadSize = FieldSize,
    TypeaheadStatus = InputStatus,
    TypeaheadStatusType = InputStatusType,
    TokenizerSize = FieldSize,
    TokenizerStatus = InputStatus,
    TokenizerStatusType = InputStatusType,
    TextInputSize = FieldSize,
    TextInputStatus = InputStatus,
    TextInputStatusType = InputStatusType,
    TextAreaSize = FieldSize,
    TextAreaStatus = InputStatus,
    TextAreaStatusType = InputStatusType,
    SelectorSize = FieldSize,
    SelectorStatus = InputStatus,
    SelectorStatusType = InputStatusType,
}

// Keep the flat TSX props of the entire input family in sync.
macro_rules! field_props {
    ($name:ident { $($extra:tt)* }) => { field_props!($name, crate::InputStatus { $($extra)* }); };
    ($name:ident, $status:ty { $($extra:tt)* }) => {
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $name {
            /// Accessible name shown above the control.
            pub label: Prop<SharedString>,
            /// Supporting content shown below the label.
            pub description: Prop<Option<SharedString>>,
            /// Visually hide the label and description while preserving their accessibility.
            #[prop(default)]
            pub is_label_hidden: Prop<bool>,
            /// Identify the value as optional. Takes precedence over isRequired.
            #[prop(default)]
            pub is_optional: Prop<bool>,
            /// Identify the value as required.
            #[prop(default)]
            pub is_required: Prop<bool>,
            /// Prevent editing and expose the disabled state.
            #[prop(default)]
            pub is_disabled: Prop<bool>,
            /// Help text available from the label's info button.
            pub label_tooltip: Prop<Option<SharedString>>,
            /// Width of the full field, including its label and feedback.
            pub width: Prop<Option<DefiniteLength>>,
            /// Validation severity and optional message.
            pub status: Prop<Option<$status>>,
            /// NSH utility classes applied to the outer field.
            pub container_class_name: Prop<Option<SharedString>>,
            /// Native style applied to the outer field.
            #[prop(default)]
            pub container_style: Prop<nsh_core::element::Style>,
            /// Placement of validation feedback.
            #[prop(default)]
            pub status_variant: Prop<crate::FieldStatusPlacement>,
            $($extra)*
        }
        impl $name {
            pub(super) fn field(&self) -> $crate::components::field::FieldParts {
                $crate::components::field::FieldParts {
                    form: $crate::components::form_layout::defaults(),
                    label: self.label, description: self.description, hidden: self.is_label_hidden,
                    optional: self.is_optional, required: self.is_required, disabled: self.is_disabled,
                    help: self.label_tooltip, width: self.width,
                    container_class: self.container_class_name, container_style: self.container_style,
                    status: { let status=self.status; Prop::bind(move || status.get().map(Into::into)) },
                    placement: self.status_variant,
                }
            }
        }
    }
}
pub(super) use field_props;

#[derive(Clone, Copy)]
pub(super) struct FieldParts {
    pub(super) form: Option<super::form_layout::FormDefaults>,
    pub label: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    pub hidden: Prop<bool>,
    pub optional: Prop<bool>,
    pub required: Prop<bool>,
    pub disabled: Prop<bool>,
    pub help: Prop<Option<SharedString>>,
    pub width: Prop<Option<DefiniteLength>>,
    pub container_class: Prop<Option<SharedString>>,
    pub container_style: Prop<nsh_core::element::Style>,
    pub status: Prop<Option<InputStatus>>,
    pub placement: Prop<FieldStatusPlacement>,
}
pub(super) fn local(en: &'static str, zh: &'static str) -> &'static str {
    let active = super::i18n::current_locale();
    let primary = active.split(['-', '_']).next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("zh") {
        zh
    } else {
        en
    }
}

pub(super) fn announce_busy(busy: impl Fn() -> bool + Copy + 'static) {
    let was_busy = stored(false);
    effect(move || {
        let current = busy();
        let previous = was_busy.replace(current);
        if current && !previous {
            after_answer(move || {
                if busy() {
                    announce_for_accessibility(local("Loading", "加载中"));
                }
            });
        }
    });
}

pub(super) fn tip(message: impl Fn() -> SharedString + Copy + 'static) -> nsh_base::TooltipElement {
    nsh_base::tooltip()
        .disabled(move || message().is_empty())
        .rounded(px(6.))
        .px(px(8.))
        .py(px(4.))
        .bg(theme::inverse_surface)
        .text_color(theme::surface)
        .child(text(message))
}

fn info_button(
    label: impl Fn() -> String + Copy + 'static,
    message: impl Fn() -> SharedString + Copy + 'static,
    icon: &'static str,
) -> View {
    let shown = signal(false);
    let tooltip = tip(message).open(move || Some(shown.get())).on_open_change(
        move |event: &nsh_base::TooltipEvent| {
            if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                shown.set(*open);
            }
        },
    );
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(label)
        .accessibility_description(message)
        .on_press(move || shown.set(!shown.get_untracked()))
        .tooltip(tooltip)
        .child(crate::icon(icon).size(crate::IconSize::Sm))
}

#[derive(Default, Clone, Copy)]
pub(super) struct FieldLabelIds {
    pub label: Option<Prop<Option<SharedString>>>,
    pub description: Option<Prop<Option<SharedString>>>,
    pub message: Option<Prop<Option<SharedString>>>,
}

pub(super) fn marker(
    optional: bool,
    required: bool,
    form: Option<super::form_layout::FormDefaults>,
) -> &'static str {
    use crate::FormOptionality;
    let default = form.and_then(|f| f.optionality.get());
    if optional {
        if default == Some(FormOptionality::Optional) {
            ""
        } else {
            local("Optional", "可选")
        }
    } else if required && default != Some(FormOptionality::Required) {
        local("Required", "必填")
    } else {
        ""
    }
}

fn field_name(
    label: Prop<SharedString>,
    optional: Prop<bool>,
    required: Prop<bool>,
    form: Option<super::form_layout::FormDefaults>,
) -> SharedString {
    let suffix = marker(optional.get(), required.get(), form);
    if suffix.is_empty() {
        label.get()
    } else {
        format!("{} · {suffix}", label.get()).into()
    }
}

impl FieldParts {
    pub fn name(self) -> SharedString {
        field_name(self.label, self.optional, self.required, self.form)
    }
    pub fn invalid(self) -> bool {
        self.status
            .get()
            .is_some_and(|s| s.r#type == InputStatusType::Error)
    }
    pub fn message(self) -> SharedString {
        self.status
            .get()
            .and_then(|s| s.message)
            .unwrap_or_default()
    }
    pub fn description(
        self,
        disabled_message: Option<SharedString>,
        readonly: bool,
    ) -> Option<SharedString> {
        let mut parts = vec![self.description.get().unwrap_or_default(), self.message()];
        if !self.optional.get()
            && self.form.and_then(|form| form.optionality.get())
                == Some(crate::FormOptionality::Required)
        {
            parts.push(local("Required", "必填").into());
        }
        if self.invalid() && self.message().is_empty() {
            parts.push(local("Invalid value", "值无效").into());
        }
        if self.disabled.get() {
            parts.extend(disabled_message);
        } else if readonly {
            parts.push(local("Read only", "只读").into());
        }
        let words = parts
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        (!words.is_empty()).then(|| {
            words
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<&str>>()
                .join(". ")
                .into()
        })
    }
    pub fn status_color(self) -> AdaptiveColor {
        self.status
            .get()
            .map_or_else(theme::control_border, |s| {
                theme::input_status_colors(s.r#type).1
            })
    }
    pub fn indicator(self) -> AnyElement {
        dynamic(move || {
            self.status.get().map(|s| {
                let icon = match s.r#type {
                    InputStatusType::Error => "error",
                    InputStatusType::Success => "success",
                    InputStatusType::Warning => "warning",
                };
                if self.placement.get() == FieldStatusPlacement::Tooltip
                    && !self.message().is_empty()
                {
                    info_button(
                        move || self.message().to_string(),
                        move || self.message(),
                        icon,
                    )
                    .into_element()
                } else {
                    crate::icon(icon).size(crate::IconSize::Sm).into_element()
                }
            })
        })
    }
    pub fn wrap(
        self,
        control: impl IntoElement,
        focus: impl Fn() + Copy + 'static,
        icon: Option<Prop<Option<NodeContent>>>,
        ids: FieldLabelIds,
        host: NodeId,
    ) -> impl IntoElement {
        let message = move || self.message();
        let label = field_label()
            .input_id(format!("field-control-{host}"))
            .label(self.label)
            .is_label_hidden(self.hidden)
            .is_disabled(self.disabled)
            .is_optional(self.optional)
            .is_required(self.required)
            .label_tooltip(self.help)
            .label_id(move || ids.label.and_then(|p| p.get()))
            .description_id(move || ids.description.and_then(|p| p.get()))
            .description(move || {
                self.description
                    .get()
                    .filter(|s| !s.is_empty())
                    .map(NodeContent::from)
            })
            .label_icon(move || {
                icon.and_then(|p| p.get())
                    .map(|i| NodeContent::element(render_icon(&i, host, "label-icon", px(16.))))
            })
            .on_label_press(move |_: &SharedString| focus());
        let beside = move || self.form.is_some_and(|form| form.beside()) && !self.hidden.get();
        let label = if let Some(form) = self.form {
            view()
                .style_when(beside, |s| s.min_w(move || form.label_width()).pt(px(5.)))
                .child(
                    view()
                        .self_start()
                        .on_layout(form.observe_label(host))
                        .child(label),
                )
                .into_element()
        } else {
            label.into_element()
        };
        let in_group = use_context::<super::input_group::InputGroupState>().is_some();
        view()
            .app_class(move || {
                let extra = in_group
                    .then_some("first:rounded-s-lg last:rounded-e-lg -ms-[1px] first:ms-0");
                match (self.container_class.get(), extra) {
                    (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                    (Some(c), None) => Some(c),
                    (None, Some(e)) => Some(e.into()),
                    (None, None) => None,
                }
            })
            .inline_style(self.container_style)
            .min_w(px(0.))
            .style_when(
                move || in_group && self.width.get().is_none(),
                |s| s.flex_1().overflow_hidden(),
            )
            .style_when(
                move || in_group && self.width.get().is_some(),
                |s| s.flex_shrink(1.0_f32).overflow_hidden(),
            )
            .w(move || self.width.get().map_or(Length::Auto, Length::from))
            .style_when(beside, |s| s.flex_row().gap(px(16.)))
            .child(label)
            .child(
                view()
                    .min_w(px(0.))
                    .style_when(beside, |s| s.flex_1())
                    .child(control)
                    .child(when(
                        move || {
                            !message().is_empty()
                                && self.placement.get() != FieldStatusPlacement::Tooltip
                        },
                        move || {
                            view()
                                .mt(move || {
                                    px(if self.placement.get() == FieldStatusPlacement::Detached {
                                        4.
                                    } else {
                                        0.
                                    })
                                })
                                .rounded(px(6.))
                                .p(px(6.))
                                .bg(move || {
                                    self.status.get().map_or_else(theme::surface, |s| {
                                        theme::input_status_colors(s.r#type).0
                                    })
                                })
                                .accessibility_live_region(move || {
                                    if self.invalid() {
                                        nsh_core::LiveRegion::Assertive
                                    } else {
                                        nsh_core::LiveRegion::Polite
                                    }
                                })
                                .child(dynamic(move || {
                                    let node = text(message)
                                        .text_size(px(12.))
                                        .text_color(move || self.status_color());
                                    match ids.message.and_then(|id| id.get()) {
                                        Some(id) => node.native_id(&id),
                                        None => node,
                                    }
                                }))
                        },
                    )),
            )
    }
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLabelProps {
    /// Accessible name shown above the control.
    pub label: Prop<SharedString>,
    /// Supporting content shown below the label.
    pub description: Prop<Option<NodeContent>>,
    /// Help text available from the label's info button.
    pub label_tooltip: Prop<Option<SharedString>>,
    /// An icon name or native content before the label.
    pub label_icon: Prop<Option<NodeContent>>,
    /// Native identifier of the labeled control, passed to onLabelPress.
    #[prop(rename = "inputID")]
    pub input_id: Prop<SharedString>,
    /// Native identifier for the label.
    #[prop(rename = "labelID")]
    pub label_id: Prop<Option<SharedString>>,
    /// Native identifier for the supporting description.
    #[prop(rename = "descriptionID")]
    pub description_id: Prop<Option<SharedString>>,
    /// Prevent editing and expose the disabled state.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Visually hide the label and description while preserving their accessibility.
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    /// Name a group without forwarding presses to a single control.
    #[prop(default)]
    pub is_group_label: Prop<bool>,
    /// Identify the value as optional. Takes precedence over isRequired.
    #[prop(default)]
    pub is_optional: Prop<bool>,
    /// Identify the value as required.
    #[prop(default)]
    pub is_required: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum FieldLabelEvent {
    /// Request focus for the control associated with this label.
    #[args(inputID)]
    LabelPress(SharedString),
}

/// Names a single input or a group and renders its optional help and description.
#[component]
pub fn FieldLabel(props: FieldLabelProps, cx: Scope<FieldLabelEvent>) -> impl IntoElement {
    let host = cx.__host();
    let form = super::form_layout::defaults();
    let name = move || field_name(props.label, props.is_optional, props.is_required, form);
    let focus = move || {
        if !props.is_group_label.get() && !props.is_disabled.get() {
            cx.emit(FieldLabelEvent::LabelPress(props.input_id.get()));
        }
    };
    let color = move || {
        if props.is_disabled.get() {
            theme::text_disabled()
        } else {
            theme::foreground()
        }
    };
    let hide_label = move |style: StyleRefinement| {
        if props.is_label_hidden.get() {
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
    dynamic(move || {
        let mut label = text(name)
            .text_color(color)
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD);
        if let Some(id) = props.label_id.get() {
            label = label.native_id(&id);
        }
        view()
            .gap(move || {
                if props.is_label_hidden.get() {
                    px(0.)
                } else {
                    px(2.)
                }
            })
            .mb(move || {
                if props.is_label_hidden.get() {
                    px(0.)
                } else {
                    px(4.)
                }
            })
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
                            .focusable(false)
                            .style_with(hide_label)
                            .label(name)
                            .on_press(focus)
                            .child(dynamic(move || {
                                props
                                    .label_icon
                                    .get()
                                    .map(|i| render_icon(&i, host, "label-icon", px(16.)))
                            }))
                            .child(label),
                    )
                    .child(when(
                        move || props.label_tooltip.get().is_some_and(|s| !s.is_empty()),
                        move || {
                            let help = info_button(
                                move || format!("{} {}", local("About", "关于"), props.label.get()),
                                move || props.label_tooltip.get().unwrap_or_default(),
                                "info",
                            );
                            if props.is_label_hidden.get() {
                                help.style_with(hide_label).focus_visible(|s| {
                                    s.relative().w(Length::Auto).h(Length::Auto).opacity(1.)
                                })
                            } else {
                                help
                            }
                        },
                    )),
            )
            .child(dynamic(move || {
                props.description.get().map(|s| {
                    let mut desc = view()
                        .style_with(hide_label)
                        .text_color(theme::secondary_foreground)
                        .text_size(px(12.))
                        .focusable(false)
                        .on_press(focus)
                        .child(s.render(host, "description"));
                    if let Some(id) = props.description_id.get() {
                        desc = desc.native_id(&id);
                    }
                    desc
                })
            }))
    })
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FieldStatusInput {
    pub r#type: InputStatusType,
    pub message: Option<SharedString>,
    #[prop(rename = "messageID")]
    pub message_id: Option<SharedString>,
}
impl From<FieldStatusInput> for InputStatus {
    fn from(s: FieldStatusInput) -> Self {
        Self {
            r#type: s.r#type,
            message: s.message,
        }
    }
}
field_props!(FieldProps, FieldStatusInput {
    /// Native identifier of the labeled control, passed to onLabelPress.
    #[prop(rename="inputID")]
    pub input_id: Prop<SharedString>,
    /// Native identifier for the label.
    #[prop(rename="labelID")]
    pub label_id: Prop<Option<SharedString>>,
    /// Native identifier for the supporting description.
    #[prop(rename="descriptionID")]
    pub description_id: Prop<Option<SharedString>>,
    /// Name a group without forwarding presses to a single control.
    #[prop(default)]
    pub is_group_label: Prop<bool>,
    /// An icon name or native content before the label.
    pub label_icon: Prop<Option<NodeContent>>,
    /// Custom control to render inside the field.
    pub children: Prop<NodeContent>,
});

#[derive(Debug, Clone, PartialEq, Event)]
pub enum FieldEvent {
    /// Request focus for the control associated with this label.
    #[args(inputID)]
    LabelPress(SharedString),
}

/// Associate a native control or group with its label, description and validation feedback.
#[component]
pub fn Field(props: FieldProps, cx: Scope<FieldEvent>) -> impl IntoElement {
    let parts = props.field();
    let host = cx.__host();
    let content = view()
        .label(move || parts.name())
        .optional_accessibility_description(move || parts.description(None, false))
        .role(move || {
            if props.is_group_label.get() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::None
            }
        })
        .child(dynamic(move || {
            props.children.get().render(host, "control")
        }));
    parts.wrap(
        content,
        move || {
            if !props.is_group_label.get_untracked() && !parts.disabled.get_untracked() {
                if let Some(focus) = props.children.get_untracked().focus_callback() {
                    spawn(async move {
                        let _ = focus.call(()).await;
                    });
                }
                cx.emit(FieldEvent::LabelPress(props.input_id.get()));
            }
        },
        Some(props.label_icon),
        FieldLabelIds {
            label: Some(props.label_id),
            description: Some(props.description_id),
            message: Some(Prop::bind(move || {
                props.status.get().and_then(|s| s.message_id)
            })),
        },
        host,
    )
}
