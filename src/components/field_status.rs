//! Status feedback box for form fields, with screen-reader announcements.
use crate::{IconColor, IconSize, InputStatusType, theme};
use nsh_core::{LineHeight, LiveRegion, PointerEvents, prelude::*};

super::theme_variant::theme_variant!(
    FieldStatusVariant,
    FieldStatusVariantMap,
    Attached,
    Attached = "attached",
    Detached = "detached",
    Tooltip = "tooltip",
);

#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldStatusProps {
    /// Severity of the validation or feedback message.
    #[prop(rename = "type")]
    pub status_type: Prop<InputStatusType>,
    /// Message text rendered and announced to assistive technology.
    pub message: Prop<SharedString>,
    /// Attached below a bordered control, or detached with a leading status icon.
    #[prop(default)]
    pub variant: Prop<FieldStatusVariant>,
    /// Optional native identifier for aria-describedby references.
    pub id: Prop<Option<SharedString>>,
}

fn status_icon_name(status_type: InputStatusType) -> &'static str {
    match status_type {
        InputStatusType::Warning => "warning",
        InputStatusType::Error => "error",
        InputStatusType::Success => "success",
    }
}

/// Validation or feedback message for a form field.
#[component]
pub fn FieldStatus(props: FieldStatusProps) -> impl IntoElement {
    effect(move || {
        let message = props.message.get();
        let _status_type = props.status_type.get();
        if !message.is_empty() {
            announce_for_accessibility(message.to_string());
        }
    });

    dynamic(move || {
        let variant = props.variant.get();
        let is_attached = variant == FieldStatusVariant::Attached;
        let status_type = props.status_type.get();
        let (bg_color, fg_color) = theme::input_status_colors(status_type);
        let live = if status_type == InputStatusType::Error {
            LiveRegion::Assertive
        } else {
            LiveRegion::Polite
        };

        let mut container = view()
            .bg(bg_color)
            .text_color(fg_color)
            .text_size(px(12.))
            .line_height(LineHeight::Points(px(20.)))
            .accessibility_live_region(move || live);

        if is_attached {
            container = container
                .mt(px(-6.))
                .pt(px(14.))
                .pb(px(8.))
                .px(px(8.))
                .rounded_b(px(8.))
                .pointer_events(PointerEvents::None)
                .child(text(props.message).text_color(fg_color));
        } else {
            container = container
                .mt(px(4.))
                .p(px(8.))
                .rounded(px(8.))
                .flex_row()
                .items_start()
                .gap(px(4.))
                .child(
                    view()
                        .h(px(20.))
                        .justify_center()
                        .flex_shrink_0()
                        .accessibility_elements_hidden(true)
                        .child(
                            crate::icon(status_icon_name(status_type))
                                .size(IconSize::Sm)
                                .color(IconColor::Inherit),
                        ),
                )
                .child(
                    text(props.message)
                        .flex_shrink(1_f32)
                        .min_w(px(0.))
                        .text_color(fg_color),
                );
        }

        if let Some(id) = props.id.get() {
            container = container.native_id(&id);
        }

        container
    })
}
