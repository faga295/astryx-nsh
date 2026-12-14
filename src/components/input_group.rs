//! Connected horizontal input row with shared size, disabled state, and static addons.
use super::field::{FieldParts, field_label};
use super::field_status::{FieldStatusVariant, field_status};
use crate::{FieldSize, InputStatus, NodeContent, theme};
use nsh_core::prelude::*;

/// Alias matching the upstream InputGroup size type.
pub type InputGroupSize = FieldSize;

#[derive(Clone, Copy)]
pub(crate) struct InputGroupState {
    pub size: Memo<FieldSize>,
    pub disabled: Memo<bool>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// Accessible name for the input group.
    pub label: Prop<SharedString>,
    /// Visually hide the label and description while keeping accessibility.
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    /// Supporting description shown below the label.
    pub description: Prop<Option<SharedString>>,
    /// Disable the group and propagate disabled state to child controls.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Identify the group as optional. Takes precedence over isRequired.
    #[prop(default)]
    pub is_optional: Prop<bool>,
    /// Identify the group as required.
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Shared control size inherited by child inputs and buttons. Defaults to md.
    pub size: Prop<Option<FieldSize>>,
    /// Validation severity and optional detached feedback message.
    pub status: Prop<Option<InputStatus>>,
    /// Help text available from the label's info button.
    pub label_tooltip: Prop<Option<SharedString>>,
    /// Optional width of the full labeled group.
    pub width: Prop<Option<DefiniteLength>>,
    /// Optional native identifier for the group label.
    #[prop(rename = "labelID")]
    pub label_id: Prop<Option<SharedString>>,
    /// Optional native identifier for the group description.
    #[prop(rename = "descriptionID")]
    pub description_id: Prop<Option<SharedString>>,
    /// Optional native identifier for the group status message.
    #[prop(rename = "statusID")]
    pub status_id: Prop<Option<SharedString>>,
    /// Input controls and addon elements rendered in a connected horizontal row.
    pub children: Prop<Children>,
}

/// Groups inputs, buttons, and static text addons in a connected horizontal row.
#[component]
pub fn InputGroup(props: InputGroupProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let parent = use_context::<InputGroupState>();
    let form = super::form_layout::defaults();

    let effective_size = computed(move || {
        props
            .size
            .get()
            .or_else(|| parent.map(|p| p.size.get()))
            .unwrap_or_default()
    });
    let effective_disabled =
        computed(move || props.is_disabled.get() || parent.is_some_and(|p| p.disabled.get()));

    let fallback_label_id: SharedString = format!("input-group-label-{host}").into();
    let label_id = stored(fallback_label_id);

    let state = InputGroupState {
        size: effective_size,
        disabled: effective_disabled,
    };
    provide_context(state);

    let parts = FieldParts {
        form,
        label: props.label,
        description: props.description,
        hidden: props.is_label_hidden,
        optional: props.is_optional,
        required: props.is_required,
        disabled: Prop::bind(move || effective_disabled.get()),
        help: props.label_tooltip,
        width: props.width,
        container_class: Prop::default(),
        container_style: Prop::default(),
        status: props.status,
        placement: Prop::new(crate::FieldStatusPlacement::Detached),
    };

    let beside = move || form.is_some_and(|f| f.beside());
    let fg_override = use_context::<theme::ForegroundOverride>().and_then(|ov| ov.0);
    let desc_color = move || {
        if let Some(Some(ov)) = fg_override.and_then(|m| m.try_get()) {
            ov
        } else {
            theme::secondary_foreground()
        }
    };
    let hide_beside_desc = move |style: nsh_core::element::StyleRefinement| {
        if props.is_label_hidden.get() {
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
        .input_id(format!("input-group-control-{host}"))
        .label(props.label)
        .is_label_hidden(props.is_label_hidden)
        .is_disabled(move || effective_disabled.get())
        .is_optional(props.is_optional)
        .is_required(props.is_required)
        .is_group_label(true)
        .label_tooltip(props.label_tooltip)
        .label_id(move || Some(props.label_id.get().unwrap_or_else(|| label_id.get())))
        .description_id(move || {
            if beside() {
                None
            } else {
                props.description_id.get()
            }
        })
        .description(move || {
            if beside() {
                None
            } else {
                props
                    .description
                    .get()
                    .filter(|s| !s.is_empty())
                    .map(NodeContent::from)
            }
        });

    let label_node = if let Some(form) = form {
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

    let row = view()
        .role(AccessibilityRole::Group)
        .label(move || parts.name())
        .optional_accessibility_description(move || parts.description(None, false))
        .accessibility_state(move || AccessibilityState {
            invalid: parts.invalid(),
            ..AccessibilityState::default()
        })
        .project_data("disabled", move || effective_disabled.get())
        .flex_row()
        .items_stretch()
        .min_w(px(0.))
        .max_w(relative(1.))
        .min_h(move || effective_size.get().height())
        .child(props.children);

    view()
        .min_w(px(0.))
        .max_w(relative(1.))
        .w(move || props.width.get().map_or(Length::Auto, Length::from))
        .style_when(beside, |s| s.flex_row().gap(px(16.)))
        .child(label_node)
        .child(
            view()
                .min_w(px(0.))
                .style_when(beside, |s| s.flex_1())
                .child(dynamic(move || {
                    if !beside() {
                        return None;
                    }
                    props.description.get().filter(|s| !s.is_empty()).map(|desc| {
                        let mut node = view()
                            .style_with(hide_beside_desc)
                            .child(
                                text(desc)
                                    .text_color(desc_color)
                                    .text_size(px(12.)),
                            );
                        if let Some(id) = props.description_id.get() {
                            node = node.native_id(&id);
                        }
                        node
                    })
                }))
                .child(row)
                .child(dynamic(move || {
                    props.status.get().and_then(|status| {
                        let message = status.message.filter(|m| !m.is_empty())?;
                        Some(
                            field_status()
                                .status_type(status.r#type)
                                .message(message)
                                .variant(FieldStatusVariant::Detached)
                                .id(props.status_id),
                        )
                    })
                })),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupTextProps {
    /// Static text or icon content rendered inside the addon cell.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

/// Static prefix or suffix text/icon addon for an InputGroup.
#[component]
pub fn InputGroupText(props: InputGroupTextProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let group = use_context::<InputGroupState>();
    theme::enable_icon_foreground_inheritance();
    let mut cell = view()
        .flex_row()
        .items_center()
        .justify_center()
        .px(px(8.))
        .min_h(move || {
            group
                .map(|g| g.size.get().height())
                .unwrap_or_else(|| FieldSize::Md.height())
        })
        .bg(super::field::muted_surface)
        .text_color(theme::secondary_foreground)
        .text_size(px(14.))
        .border_1()
        .border_color(super::field::control_border)
        .flex_shrink_0()
        .opacity(move || {
            if group.is_some_and(|g| g.disabled.get()) {
                0.5_f32
            } else {
                1.0
            }
        });
    if group.is_some() {
        cell = cell.app_class(move || Some(super::field::input_group_item_class()));
    } else {
        cell = cell.rounded(theme::radius_element);
    }
    cell.child(dynamic(move || {
        props.children.get().render(host, "children")
    }))
}
