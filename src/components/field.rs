//! Label, help and validation shared by Astryx form controls.
use super::{
    field_status::{AttachedStatusOverlap, FieldStatusVariant, field_status},
    icon::render_icon,
    interaction::{self, InteractiveChromeOptions},
};
use crate::{IconColor, IconSize, InputStatus, InputStatusType, NodeContent, theme};
use nsh_core::{NodeId, PointerEvents, element::StyleRefinement, prelude::*};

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
pub(super) fn effective_rtl() -> bool {
    use_context::<super::i18n::I18nContext>()
        .map(|ctx| ctx.direction.get() == crate::TextDirection::Rtl)
        .unwrap_or_else(nsh_core::element::layout_rtl)
}

pub(super) fn inline_row(style: StyleRefinement, rtl: bool) -> StyleRefinement {
    if rtl != nsh_core::element::layout_rtl() {
        style.flex_row_reverse()
    } else {
        style.flex_row()
    }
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

pub(super) fn control_surface() -> AdaptiveColor {
    use super::media_theme::{ResolvedMediaSide, current_media_side};
    let base = theme::surface();
    match current_media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub(super) fn control_foreground() -> AdaptiveColor {
    theme::ambient_foreground()
}

pub(super) fn control_border() -> AdaptiveColor {
    use super::media_theme::{ResolvedMediaSide, current_media_side};
    let base = theme::adaptive("astryx-border-control", AdaptiveColor::rgb(0x848484, 0x777777));
    match current_media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub(super) fn accent_muted() -> AdaptiveColor {
    use super::media_theme::{ResolvedMediaSide, current_media_side};
    let base = theme::adaptive("astryx-accent-muted", AdaptiveColor::rgb(0xd4d4d4, 0x474747));
    match current_media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub(super) fn muted_surface() -> AdaptiveColor {
    use super::media_theme::{ResolvedMediaSide, current_media_side};
    let base = theme::adaptive(
        "astryx-background-muted",
        AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
    );
    match current_media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub(super) fn status_border_color(status: InputStatusType) -> AdaptiveColor {
    match status {
        InputStatusType::Error => {
            theme::adaptive("astryx-border-error", AdaptiveColor::rgb(0xc0262c, 0xffaea7))
        }
        InputStatusType::Warning => {
            theme::adaptive("astryx-border-warning", AdaptiveColor::rgb(0x836700, 0xeec448))
        }
        InputStatusType::Success => {
            theme::adaptive("astryx-border-success", AdaptiveColor::rgb(0x2f7d33, 0x90ca90))
        }
    }
}

pub(super) fn status_icon_color(status: InputStatusType) -> IconColor {
    match status {
        InputStatusType::Error => IconColor::Error,
        InputStatusType::Warning => IconColor::Warning,
        InputStatusType::Success => IconColor::Success,
    }
}

pub(super) fn hover_inset_ring_color(status: Option<InputStatus>) -> AdaptiveColor {
    match status.map(|s| s.r#type) {
        Some(InputStatusType::Error) => AdaptiveColor::rgb(0xde4745, 0xde4745).opacity(0x4d as f32 / 255.0),
        Some(InputStatusType::Warning) => AdaptiveColor::rgb(0xf8d36a, 0xf8d36a).opacity(0x4d as f32 / 255.0),
        Some(InputStatusType::Success) => AdaptiveColor::rgb(0x2f7d33, 0x2f7d33).opacity(0x4d as f32 / 255.0),
        None => control_border().opacity(0.3),
    }
}

/// Keeps native `<input>` / `<textarea>` computed font size at `14px` even when a
/// Web host page sets `:root { font-size: 14px }` (`font_scale() == 0.88`), while
/// preserving user accessibility zoom when `font_scale() >= 1.0`.
pub(super) fn body_input_font_size() -> Points {
    let scale = font_scale();
    if scale > 0.0 && scale < 1.0 {
        px(14.0 / scale)
    } else {
        px(14.0)
    }
}

/// Shared joined-corner and border-overlap class for direct children of `InputGroup`.
pub(super) fn input_group_item_class() -> SharedString {
    let r = theme::radius_element().0;
    format!("rounded-none first:rounded-s-[{r}px] last:rounded-e-[{r}px] -ms-[1px] first:ms-0")
        .into()
}

/// Compact 20x20 ghost clear button shared by `TextInput`, `NumberInput`, and `FileInput`.
pub(super) fn input_clear_button(
    label: impl Fn() -> String + Copy + 'static,
    on_clear: impl Fn() + Copy + 'static,
) -> View {
    interaction::interactive_chrome(
        view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .w(px(20.))
            .h(px(20.))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme::radius_inner)
            .label(label)
            .tooltip(tip(move || local("Clear", "清除").into()))
            .on_press(move || on_clear())
            .child(
                crate::icon("close")
                    .size(IconSize::Sm)
                    .color(IconColor::Secondary),
            ),
        || true,
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
pub(super) struct SecondaryIconSlotProps {
    pub content: Prop<Option<NodeContent>>,
    pub host: Prop<NodeId>,
    pub key_name: Prop<SharedString>,
}

/// Renders an optional start icon in Neutral secondary icon color while establishing
/// `IconForegroundInherited` so `<Icon />` elements inherit the secondary color in dark mode.
#[component]
pub(super) fn SecondaryIconSlot(props: SecondaryIconSlotProps) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(theme::icon_secondary)
        .child(dynamic(move || {
            let host = props.host.get();
            let key = props.key_name.get();
            props
                .content
                .get()
                .map(|i| render_icon(&i, host, key.as_ref(), px(16.)))
        }))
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
    icon_size: IconSize,
    icon_color: IconColor,
) -> View {
    let shown = signal(false);
    let tooltip = tip(message).open(move || Some(shown.get())).on_open_change(
        move |event: &nsh_base::TooltipEvent| {
            if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                shown.set(*open);
            }
        },
    );
    interaction::interactive_chrome(
        view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .pointer_events(PointerEvents::Auto)
            .items_center()
            .justify_center()
            .rounded(theme::radius_full)
            .label(label)
            .accessibility_description(message)
            .on_press(move || shown.set(!shown.get_untracked()))
            .tooltip(tooltip)
            .child(crate::icon(icon).size(icon_size).color(icon_color)),
        || true,
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    )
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
    /// Resolves `Attached` -> `Detached` whenever `detached()` is true (for unbordered
    /// controls such as `FileInput(mode="dropzone")`, `CheckboxList`, or `RadioList`),
    /// preserving explicit `Tooltip` placement.
    pub(super) fn with_detached_when(
        mut self,
        detached: impl Fn() -> bool + Copy + 'static,
    ) -> Self {
        let placement = self.placement;
        self.placement = Prop::bind(move || {
            let requested = placement.get();
            if detached() && requested == FieldStatusPlacement::Attached {
                FieldStatusPlacement::Detached
            } else {
                requested
            }
        });
        self
    }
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
        if !self.disabled.get() && readonly {
            parts.push(local("Read only", "只读").into());
        }
        let words = parts
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        let existing = (!words.is_empty()).then(|| {
            words
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<&str>>()
                .join(". ")
                .into()
        });
        if self.disabled.get() {
            interaction::disabled_accessibility_description(true, disabled_message, existing)
        } else {
            existing
        }
    }
    pub fn status_color(self) -> AdaptiveColor {
        self.status
            .get()
            .map_or_else(control_border, |s| status_border_color(s.r#type))
    }
    pub fn indicator(self) -> AnyElement {
        let in_group = use_context::<super::input_group::InputGroupState>().is_some();
        dynamic(move || {
            if in_group || self.placement.get() == FieldStatusPlacement::Detached {
                return None;
            }
            self.status.get().map(|s| {
                let icon = match s.r#type {
                    InputStatusType::Error => "error",
                    InputStatusType::Success => "success",
                    InputStatusType::Warning => "warning",
                };
                let color = status_icon_color(s.r#type);
                if self.placement.get() == FieldStatusPlacement::Tooltip
                    && !self.message().is_empty()
                {
                    let status_type = s.r#type;
                    info_button(
                        move || {
                            match status_type {
                                InputStatusType::Error => local("Error details", "错误详情"),
                                InputStatusType::Warning => local("Warning details", "警告详情"),
                                InputStatusType::Success => local("Success details", "成功详情"),
                            }
                            .to_owned()
                        },
                        move || self.message(),
                        icon,
                        IconSize::Md,
                        color,
                    )
                    .into_element()
                } else {
                    crate::icon(icon)
                        .size(IconSize::Md)
                        .color(color)
                        .into_element()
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
        self.wrap_with_options(control, focus, icon, ids, host, None, Prop::new(false))
    }
    pub fn wrap_sized(
        self,
        control: impl IntoElement,
        focus: impl Fn() + Copy + 'static,
        icon: Option<Prop<Option<NodeContent>>>,
        ids: FieldLabelIds,
        host: NodeId,
        control_size: Memo<FieldSize>,
    ) -> impl IntoElement {
        self.wrap_with_options(
            control,
            focus,
            icon,
            ids,
            host,
            Some(control_size),
            Prop::new(false),
        )
    }
    fn wrap_with_options(
        self,
        control: impl IntoElement,
        focus: impl Fn() + Copy + 'static,
        icon: Option<Prop<Option<NodeContent>>>,
        ids: FieldLabelIds,
        host: NodeId,
        control_size: Option<Memo<FieldSize>>,
        is_group_label: Prop<bool>,
    ) -> impl IntoElement {
        // `Attached` always owns half-height overlap (default `FieldSize::Md` = 16pt when
        // `control_size` is `None`, matching upstream `--_field-status-overlap`). Unbordered
        // controls opt into `Detached` via `FieldParts::with_detached_when(...)`.
        let overlap = computed(move || {
            control_size.map_or(FieldSize::Md.height().0 * 0.5, |s| s.get().height().0 * 0.5)
        });
        provide_context(AttachedStatusOverlap(overlap));

        // Tooltip status placement renders no FieldStatus box, so announce status
        // changes here to match upstream `useFieldStatusAnnouncement`.
        effect(move || {
            if self.placement.get() == FieldStatusPlacement::Tooltip {
                let message = self.message();
                let _kind = self.status.get().map(|s| s.r#type);
                if !message.is_empty() {
                    announce_for_accessibility(message.to_string());
                }
            }
        });

        let beside = move || self.form.is_some_and(|form| form.beside());
        let fg_override = use_context::<theme::ForegroundOverride>().and_then(|ov| ov.0);
        let desc_color = move || {
            if let Some(Some(ov)) = fg_override.and_then(|m| m.try_get()) {
                ov
            } else {
                theme::secondary_foreground()
            }
        };
        let hide_beside_desc = move |style: StyleRefinement| {
            if self.hidden.get() {
                style
                    .absolute()
                    .w(px(1.))
                    .h(px(1.))
                    .overflow_hidden()
                    .opacity(0.)
            } else {
                style.mb(px(4.))
            }
        };
        let label = field_label()
            .input_id(format!("field-control-{host}"))
            .label(self.label)
            .is_label_hidden(self.hidden)
            .is_disabled(self.disabled)
            .is_optional(self.optional)
            .is_required(self.required)
            .is_group_label(is_group_label)
            .label_tooltip(self.help)
            .label_id(move || ids.label.and_then(|p| p.get()))
            .description_id(move || {
                if beside() {
                    None
                } else {
                    ids.description.and_then(|p| p.get())
                }
            })
            .description(move || {
                if beside() {
                    None
                } else {
                    self.description
                        .get()
                        .filter(|s| !s.is_empty())
                        .map(NodeContent::from)
                }
            })
            .label_icon(move || {
                icon.and_then(|p| p.get())
                    .map(|i| NodeContent::element(render_icon(&i, host, "label-icon", px(16.))))
            })
            .on_label_press(move |_: &SharedString| focus());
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
        let status_node = dynamic(move || {
            let placement = self.placement.get();
            if placement == FieldStatusPlacement::Tooltip {
                return None;
            }
            let status = self.status.get()?;
            let message = status.message.filter(|m| !m.is_empty())?;
            let variant = match placement {
                FieldStatusPlacement::Attached => FieldStatusVariant::Attached,
                FieldStatusPlacement::Detached => FieldStatusVariant::Detached,
                FieldStatusPlacement::Tooltip => return None,
            };
            Some(
                field_status()
                    .status_type(status.r#type)
                    .message(message)
                    .variant(variant)
                    .id(move || ids.message.and_then(|id| id.get())),
            )
        });
        view()
            .app_class(move || {
                let extra = in_group.then(input_group_item_class);
                match (self.container_class.get(), extra) {
                    (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                    (Some(c), None) => Some(c),
                    (None, Some(e)) => Some(e),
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
                    .child(dynamic(move || {
                        if !beside() {
                            return None;
                        }
                        self.description.get().filter(|s| !s.is_empty()).map(|desc| {
                            let mut node = view().style_with(hide_beside_desc).child(
                                text(desc)
                                    .text_size(px(12.))
                                    .text_color(desc_color),
                            );
                            if let Some(id) = ids.description.and_then(|p| p.get()) {
                                node = node.native_id(&id);
                            }
                            node
                        })
                    }))
                    .child(
                        view()
                            .min_w(px(0.))
                            .style_when(
                                move || self.placement.get() == FieldStatusPlacement::Attached,
                                |s| s.z_index(0),
                            )
                            .child(
                                view()
                                    .min_w(px(0.))
                                    .style_when(
                                        move || {
                                            self.placement.get() == FieldStatusPlacement::Attached
                                        },
                                        |s| s.z_index(1),
                                    )
                                    .child(control),
                            )
                            .child(
                                view()
                                    .min_w(px(0.))
                                    .style_when(
                                        move || {
                                            self.placement.get() == FieldStatusPlacement::Attached
                                        },
                                        |s| s.z_index(-1),
                                    )
                                    .child(status_node),
                            ),
                    ),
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
    theme::enable_icon_foreground_inheritance();
    let host = cx.__host();
    let form = super::form_layout::defaults();
    let name = move || field_name(props.label, props.is_optional, props.is_required, form);
    let suffix = move || marker(props.is_optional.get(), props.is_required.get(), form);
    let fg_override = use_context::<theme::ForegroundOverride>().and_then(|ov| ov.0);
    let color = move || {
        if props.is_disabled.get() {
            theme::text_disabled()
        } else if let Some(Some(ov)) = fg_override.and_then(|m| m.try_get()) {
            ov
        } else {
            theme::secondary_foreground()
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
        let is_group = props.is_group_label.get();
        let label_text = text(props.label)
            .text_color(color)
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM);
        let mut label_row = view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .text_color(color)
            .style_with(hide_label)
            .label(name)
            .child(dynamic(move || {
                props
                    .label_icon
                    .get()
                    .map(|i| render_icon(&i, host, "label-icon", px(16.)))
            }))
            .child(label_text)
            .child(dynamic(move || {
                let mark = suffix();
                (!mark.is_empty()).then(move || {
                    text(format!("\u{2219} {mark}"))
                        .text_color(color)
                        .text_size(px(12.))
                        .font_weight(FontWeight::NORMAL)
                })
            }));
        if let Some(id) = props.label_id.get() {
            label_row = label_row.native_id(&id);
        }
        if !is_group {
            label_row = interaction::interactive_cursor(
                interaction::non_button_pointer_activate(
                    label_row,
                    move || props.is_disabled.get(),
                    move |_| {
                        cx.emit(FieldLabelEvent::LabelPress(props.input_id.get()));
                    },
                ),
                move || !props.is_disabled.get(),
            );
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
                    .child(label_row)
                    .child(when(
                        move || props.label_tooltip.get().is_some_and(|s| !s.is_empty()),
                        move || {
                            let help = info_button(
                                move || format!("{} {}", local("About", "关于"), props.label.get()),
                                move || props.label_tooltip.get().unwrap_or_default(),
                                "info",
                                IconSize::Sm,
                                IconColor::Secondary,
                            );
                            help.style_with(hide_label).focus_visible(|s| {
                                s.relative().w(Length::Auto).h(Length::Auto).opacity(1.)
                            })
                        },
                    )),
            )
            .child(dynamic(move || {
                props.description.get().map(|s| {
                    let mut desc = view()
                        .style_with(hide_label)
                        .text_color(move || {
                            if let Some(Some(ov)) = fg_override.and_then(|m| m.try_get()) {
                                ov
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .text_size(px(12.))
                        .child(s.render(host, "description"));
                    if let Some(id) = props.description_id.get() {
                        desc = desc.native_id(&id);
                    }
                    if !is_group {
                        desc = interaction::interactive_cursor(
                            interaction::non_button_pointer_activate(
                                desc,
                                move || props.is_disabled.get(),
                                move |_| {
                                    cx.emit(FieldLabelEvent::LabelPress(props.input_id.get()));
                                },
                            ),
                            move || !props.is_disabled.get(),
                        );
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
        .text_color(theme::foreground)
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
    parts.wrap_with_options(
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
        None,
        props.is_group_label,
    )
}
