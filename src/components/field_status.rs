//! Status feedback box for form fields, with screen-reader announcements.
use crate::{IconColor, IconSize, InputStatusType, theme};
use nsh_core::{LineHeight, LiveRegion, PointerEvents, element::after_render, prelude::*};

super::theme_variant::theme_variant!(
    FieldStatusVariant,
    FieldStatusVariantMap,
    Attached,
    Attached = "attached",
    Detached = "detached",
    Tooltip = "tooltip",
);

/// Context provided by `Field` / `FieldParts` carrying half the control height
/// (`14px` sm, `16px` md, `18px` lg) for attached `FieldStatus` overlap,
/// matching upstream `--_field-status-overlap`.
#[derive(Clone, Copy)]
pub(super) struct AttachedStatusOverlap(pub Memo<f32>);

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
    theme::enable_icon_foreground_inheritance();
    let overlap_ctx = use_context::<AttachedStatusOverlap>();
    let in_field = overlap_ctx.is_some();
    let overlap = move || overlap_ctx.map_or(6.0_f32, |ctx| ctx.0.get());

    effect(move || {
        let message = props.message.get();
        let _status_type = props.status_type.get();
        if !message.is_empty() {
            announce_for_accessibility(message.to_string());
        }
    });

    // Upstream `useEntryAnimation('slideDown')`: starts 8px above at opacity 0
    // and settles to y=0 / opacity 1 over `--duration-fast-max` (165ms) with
    // `--ease-standard`, disabled under `reduce_motion()`.
    let entered = signal(reduce_motion());
    if !reduce_motion() {
        after_render(move || entered.set(true));
    }

    let is_attached = move || props.variant.get() == FieldStatusVariant::Attached;
    let is_detached = move || props.variant.get() == FieldStatusVariant::Detached;
    let colors = move || theme::input_status_colors(props.status_type.get());

    dynamic(move || {
        let mut container = view()
            .bg(move || colors().0)
            .text_color(move || colors().1)
            .text_size(px(12.))
            .line_height(LineHeight::Points(px(20.)))
            .accessibility_live_region(move || {
                if props.status_type.get() == InputStatusType::Error {
                    LiveRegion::Assertive
                } else {
                    LiveRegion::Polite
                }
            })
            .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST_MAX))
            .opacity(move || {
                if entered.get() || reduce_motion() {
                    1.0_f32
                } else {
                    0.0_f32
                }
            })
            .translate_y(move || {
                px(if entered.get() || reduce_motion() {
                    0.0
                } else {
                    -theme::LAYER_ENTER_STEP
                })
            })
            .style_with(move |s| {
                if is_attached() {
                    let ov = overlap();
                    let s = s
                        .mt(px(-ov))
                        .pt(px(ov + 8.))
                        .pb(px(8.))
                        .px(px(8.))
                        .rounded_b(theme::radius_element())
                        .pointer_events(PointerEvents::None);
                    if in_field && ov > 0.0 {
                        s.z_index(-1)
                    } else {
                        s
                    }
                } else {
                    s.mt(px(4.)).p(px(8.)).rounded(theme::radius_element())
                }
            })
            .child(dynamic(move || {
                let fg_color = colors().1;
                if is_detached() {
                    let status_type = props.status_type.get();
                    view()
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
                        )
                        .into_element()
                } else {
                    text(props.message).text_color(fg_color).into_element()
                }
            }));

        if let Some(id) = props.id.get() {
            container = container.native_id(&id);
        }

        container
    })
}
