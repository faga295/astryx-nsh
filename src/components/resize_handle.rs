//! A focusable grip that requests changes to an adjacent pane's size.

use crate::theme;
use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, Cursor, KeyCapture, KeyEvent,
    geometry::{Along, Axis},
    keymap::{Key, Keystroke, Modifiers},
    prelude::*,
};

const HIT_WIDTH: Points = px(16.);
const GRIP_WIDTH: Points = px(3.);
const GRIP_LENGTH: Points = px(32.);
const KEY_STEP: f32 = 10.;
const LARGE_KEY_STEP: f32 = 50.;

/// The pane size and appearance of a [`ResizeHandle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizeHandleProps {
    /// Accessible name of the pane being resized.
    pub label: Prop<SharedString>,
    /// Current pane size in points, owned by the application.
    pub size: Prop<f32>,
    /// Minimum pane size in points.
    pub min_size: Prop<f32>,
    /// Maximum pane size in points.
    pub max_size: Prop<f32>,
    /// Direction of motion. A horizontal axis draws a vertical grip.
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// Grow toward the left or top for a pane after the grip.
    #[prop(default)]
    pub is_reversed: Prop<bool>,
    /// Draw a divider through the center of the grip.
    #[prop(default)]
    pub has_divider: Prop<bool>,
    /// Show the grip at rest as well as on hover, focus and drag.
    #[prop(default = true)]
    pub is_always_visible: Prop<bool>,
    /// Prevent resizing and remove the handle from the Tab order.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Resize requests emitted by a [`ResizeHandle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizeHandleEvent {
    /// Apply this size in points to the pane and pass it back as `size`.
    #[args(size)]
    Resize(f32),
}

#[derive(Clone, Copy)]
struct SizeRange {
    min: f32,
    max: f32,
    current: f32,
}

impl SizeRange {
    fn new(min: f32, max: f32, current: f32) -> Self {
        let min = if min.is_finite() { min.max(0.) } else { 0. };
        let max = if max.is_finite() { max.max(min) } else { min };
        let current = if current.is_finite() {
            current.clamp(min, max)
        } else {
            min
        };
        Self { min, max, current }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    axis: Axis,
    direction: f32,
    start_size: f32,
    last_size: f32,
}

fn resize_keys(axis: Axis) -> KeyCapture {
    let arrows = match axis {
        Axis::Horizontal => [Key::Left, Key::Right],
        Axis::Vertical => [Key::Up, Key::Down],
    };
    let stroke = |key, shift| Keystroke {
        key,
        modifiers: Modifiers {
            shift,
            ..Modifiers::default()
        },
    };
    KeyCapture::keys(
        [stroke(Key::Home, false), stroke(Key::End, false)]
            .into_iter()
            .chain(
                arrows
                    .into_iter()
                    .flat_map(|key| [stroke(key, false), stroke(key, true)]),
            ),
    )
}

/// Renders a Neutral resize grip with a controlled size and keyboard support.
#[component]
pub fn ResizeHandle(props: ResizeHandleProps, cx: Scope<ResizeHandleEvent>) -> impl IntoElement {
    let range =
        move || SizeRange::new(props.min_size.get(), props.max_size.get(), props.size.get());
    let direction = move || if props.is_reversed.get() { -1. } else { 1. };
    let request = move |size: f32, bounds: SizeRange| {
        let size = size.clamp(bounds.min, bounds.max);
        if !props.disabled.get_untracked() && size != bounds.current {
            cx.emit(ResizeHandleEvent::Resize(size));
        }
    };
    let drag = signal(None::<Drag>);
    let hovered = signal(false);
    let focused = signal(false);
    effect(move || {
        props.axis.get();
        props.is_reversed.get();
        if props.disabled.get() || drag.get_untracked().is_some() {
            drag.set(None);
        }
    });
    let move_drag = move |event: &ResponderEvent| {
        if let Some(mut active) = drag.get_untracked() {
            let bounds = range();
            let offset = event.gesture.delta.along(active.axis).0;
            let next =
                (active.start_size + offset * active.direction).clamp(bounds.min, bounds.max);
            if next.is_finite() && next != active.last_size {
                active.last_size = next;
                drag.set(Some(active));
                request(next, bounds);
            }
        }
    };
    let divider = view()
        .absolute()
        .pointer_events(PointerEvents::None)
        .bg(theme::border)
        .style_with(move |s| {
            let s = s.opacity(if props.has_divider.get() { 1. } else { 0. });
            let center = (HIT_WIDTH - px(1.)) / 2.;
            match props.axis.get() {
                Axis::Horizontal => s.top(px(0.)).bottom(px(0.)).left(center).w(px(1.)),
                Axis::Vertical => s.left(px(0.)).right(px(0.)).top(center).h(px(1.)),
            }
        });
    let grip = view()
        .pointer_events(PointerEvents::None)
        .rounded(GRIP_WIDTH)
        .style_with(move |s| {
            let dragging = drag.get().is_some();
            let visible =
                props.is_always_visible.get() || hovered.get() || focused.get() || dragging;
            let s = s.opacity(if visible { 1. } else { 0. }).bg(if dragging {
                theme::accent()
            } else {
                theme::foreground().opacity(0.45)
            });
            match props.axis.get() {
                Axis::Horizontal => s.w(GRIP_WIDTH).h(GRIP_LENGTH).max_h(relative(1.)),
                Axis::Vertical => s.w(GRIP_LENGTH).h(GRIP_WIDTH).max_w(relative(1.)),
            }
        });

    view()
        .relative()
        .self_stretch()
        .flex_shrink_0()
        .justify_center()
        .items_center()
        .style_with(move |s| match (props.axis.get(), props.disabled.get()) {
            (Axis::Horizontal, disabled) => s.w(HIT_WIDTH).cursor(if disabled {
                Cursor::Default
            } else {
                Cursor::ColResize
            }),
            (Axis::Vertical, disabled) => s.h(HIT_WIDTH).cursor(if disabled {
                Cursor::Default
            } else {
                Cursor::RowResize
            }),
        })
        .child(divider)
        .child(grip)
        .disabled(props.disabled)
        .disabled_style(|s| s.opacity(0.45))
        .focusable(move || !props.disabled.get())
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_orientation(move || Some(props.axis.get()))
        .accessibility_value(move || {
            let bounds = range();
            Some(AccessibilityValue {
                min: Some(bounds.min),
                max: Some(bounds.max),
                now: Some(bounds.current),
                text: None,
            })
        })
        .accessibility_actions(move || {
            if props.disabled.get() {
                return Vec::new();
            }
            ["increment", "decrement"]
                .into_iter()
                .map(|name| AccessibilityActionDef {
                    name: name.into(),
                    label: None,
                })
                .collect()
        })
        .on_accessibility_action(move |action: &str| {
            let bounds = range();
            match action {
                "increment" => request(bounds.current + KEY_STEP, bounds),
                "decrement" => request(bounds.current - KEY_STEP, bounds),
                _ => {}
            }
        })
        .capture_keys(move || resize_keys(props.axis.get()))
        .on_key_down(move |event: &KeyEvent| {
            if !event.default_prevented || drag.get_untracked().is_some() {
                return;
            }
            let bounds = range();
            let step = if event.modifiers.shift {
                LARGE_KEY_STEP
            } else {
                KEY_STEP
            } * direction();
            let size = match (props.axis.get(), event.key.as_ref()) {
                (Axis::Horizontal, "ArrowLeft") | (Axis::Vertical, "ArrowUp") => {
                    bounds.current - step
                }
                (Axis::Horizontal, "ArrowRight") | (Axis::Vertical, "ArrowDown") => {
                    bounds.current + step
                }
                (_, "Home") => bounds.min,
                (_, "End") => bounds.max,
                _ => return,
            };
            request(size, bounds);
        })
        // As with NSH sliders, a press makes the grip focusable while the responder owns the drag.
        .on_press(|| {})
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
            if !props.disabled.get_untracked() {
                claim.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |_: &ResponderEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            let start_size = range().current;
            drag.set(Some(Drag {
                axis: props.axis.get_untracked(),
                direction: direction(),
                start_size,
                last_size: start_size,
            }));
        })
        .on_responder_move(move_drag)
        .on_responder_release(move |event: &ResponderEvent| {
            move_drag(event);
            drag.set(None);
        })
        .on_responder_terminate(move |_: &ResponderEvent| drag.set(None))
}

#[cfg(test)]
mod tests {
    use super::SizeRange;

    #[test]
    fn clamps_current_size_to_bounds() {
        assert_eq!(SizeRange::new(80., 200., 50.).current, 80.);
        assert_eq!(SizeRange::new(80., 200., 120.).current, 120.);
        assert_eq!(SizeRange::new(80., 200., 250.).current, 200.);
    }

    #[test]
    fn normalizes_invalid_sizes() {
        let bounds = SizeRange::new(-10., 100., 25.);
        assert_eq!((bounds.min, bounds.max, bounds.current), (0., 100., 25.));

        let reversed = SizeRange::new(80., 40., 100.);
        assert_eq!(
            (reversed.min, reversed.max, reversed.current),
            (80., 80., 80.)
        );

        let non_finite = SizeRange::new(f32::NAN, f32::INFINITY, f32::NEG_INFINITY);
        assert_eq!(
            (non_finite.min, non_finite.max, non_finite.current),
            (0., 0., 0.)
        );
    }
}
