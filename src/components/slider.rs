use super::{collection_focus, field::local};
use crate::{FieldStatusInput, FieldStatusPlacement, InputStatus, SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityActionDef, AccessibilityValue,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, layout_rtl},
    geometry::Axis,
    prelude::*,
};
use std::sync::Arc;

const TRACK_SIZE: f32 = 4.;
const THUMB_SIZE: f32 = 20.;
const VERTICAL_TRACK_HEIGHT: f32 = 160.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SliderValue {
    Single(f64),
    Range([f64; 2]),
}

impl Default for SliderValue {
    fn default() -> Self {
        Self::Single(0.)
    }
}

impl JsValue for SliderValue {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SliderValue", |_| {
            "export type SliderValue = number | [number, number];".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            return Ok(Self::Single(n));
        }
        let pair = Vec::<f64>::from_js(v)?;
        if pair.len() == 2 {
            Ok(Self::Range([pair[0], pair[1]]))
        } else {
            Err(v.expected("a number or [min, max] tuple"))
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match *self {
            Self::Single(n) => n.to_js(h),
            Self::Range([a, b]) => vec![a, b].to_js(h),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SliderValueDisplay {
    #[default]
    Tooltip,
    Text,
    None,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SliderMark {
    pub value: f64,
    pub label: Option<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    pub label: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    #[prop(default)]
    pub is_optional: Prop<bool>,
    #[prop(default)]
    pub is_required: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub label_tooltip: Prop<Option<SharedString>>,
    pub width: Prop<Option<DefiniteLength>>,
    pub status: Prop<Option<InputStatus>>,
    #[prop(default)]
    pub value: Prop<SliderValue>,
    #[prop(default = 0.)]
    pub min: Prop<f64>,
    #[prop(default = 100.)]
    pub max: Prop<f64>,
    #[prop(default = 1.)]
    pub step: Prop<f64>,
    #[prop(default)]
    pub orientation: Prop<SliderOrientation>,
    pub format_value: Prop<Option<SyncCallbackProp<f64, SharedString>>>,
    #[prop(default)]
    pub value_display: Prop<SliderValueDisplay>,
    #[prop(default)]
    pub marks: Prop<Vec<SliderMark>>,
    #[prop(default)]
    pub min_steps_between_thumbs: Prop<u32>,
    pub html_name: Prop<Option<SharedString>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    #[args(event)]
    Change(SliderValue),
    #[args(event)]
    ChangeEnd(SliderValue),
}

fn decimal_precision(num: f64) -> usize {
    let s = format!("{num}");
    s.split('.').nth(1).map_or(0, str::len).min(12)
}

pub(crate) fn snap_to_step(val: f64, min: f64, max: f64, step: f64) -> f64 {
    let clamped = val.clamp(min, max);
    if !step.is_finite() || step <= 0. {
        return clamped;
    }
    let steps = ((clamped - min) / step).round();
    let snapped = (min + steps * step).clamp(min, max);
    let prec = decimal_precision(min).max(decimal_precision(step));
    let factor = 10f64.powi(prec as i32);
    (snapped * factor).round() / factor
}

fn progress_of(val: f64, min: f64, max: f64) -> f32 {
    if !max.is_finite() || !min.is_finite() || (max - min).abs() < f64::EPSILON {
        return 0.;
    }
    ((val - min) / (max - min)).clamp(0., 1.) as f32
}

fn default_format(v: f64) -> SharedString {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64).into()
    } else {
        format!("{v}").into()
    }
}

/// Accessible single-thumb or range slider with keyboard, pointer drag, marks, and formatted value output.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let track_ref = element_ref();
    let track_bounds = signal(Bounds::<Points>::default());
    let track_page = signal(None::<Point<Points>>);
    let active_thumb = signal(None::<usize>);
    let last_drag_value = stored(None::<SliderValue>);
    let drag_seq = stored(0u64);
    let formatted_a = signal(SharedString::default());
    let formatted_b = signal(SharedString::default());

    let bounds = move || {
        let min = props.min.get_untracked();
        let max = props.max.get_untracked();
        let step = props.step.get_untracked();
        let step = if step.is_finite() && step > 0. {
            step
        } else {
            1.
        };
        (min, max.max(min), step)
    };

    effect(move || {
        let val = props.value.get();
        let fmt = props.format_value.get();
        match val {
            SliderValue::Single(v) => {
                formatted_a.set(default_format(v));
                if let Some(f) = fmt {
                    let fut = f.call(v);
                    spawn(async move {
                        if let Ok(s) = fut.await {
                            formatted_a.set(s);
                        }
                    });
                }
            }
            SliderValue::Range([a, b]) => {
                formatted_a.set(default_format(a));
                formatted_b.set(default_format(b));
                if let Some(f) = fmt {
                    let fa = f.call(a);
                    let fb = f.call(b);
                    spawn(async move {
                        if let Ok(sa) = fa.await {
                            formatted_a.set(sa);
                        }
                        if let Ok(sb) = fb.await {
                            formatted_b.set(sb);
                        }
                    });
                }
            }
        }
    });

    let compute_updated = move |thumb_index: usize, raw_target: f64| -> SliderValue {
        let (min, max, step) = bounds();
        let gap = (props.min_steps_between_thumbs.get_untracked() as f64) * step;
        let snapped = snap_to_step(raw_target, min, max, step);
        match props.value.get_untracked() {
            SliderValue::Single(_) => SliderValue::Single(snapped),
            SliderValue::Range([low, high]) => {
                if thumb_index == 0 {
                    let next_low = snap_to_step(snapped.min(high - gap), min, max, step);
                    SliderValue::Range([next_low, high])
                } else {
                    let next_high = snap_to_step(snapped.max(low + gap), min, max, step);
                    SliderValue::Range([low, next_high])
                }
            }
        }
    };

    let emit_step = move |thumb_index: usize, raw_target: f64, commit: bool| {
        if props.is_disabled.get_untracked() {
            return;
        }
        let next = compute_updated(thumb_index, raw_target);
        if next != props.value.get_untracked() {
            cx.emit(SliderEvent::Change(next));
        }
        if commit {
            cx.emit(SliderEvent::ChangeEnd(next));
        }
    };

    let sync_track_geometry = move || {
        let fut = track_ref.measure();
        spawn(async move {
            if let Some(m) = fut.await {
                track_bounds.set(m.frame);
                track_page.set(Some(m.page));
            }
        });
    };

    let value_from_local = move |local: Point<Points>, size: Size<Points>| -> f64 {
        let (min, max, _step) = bounds();
        let horizontal = props.orientation.get_untracked() == SliderOrientation::Horizontal;
        let frac = if horizontal {
            let travel = (size.width.0 - THUMB_SIZE).max(1.);
            let local_x = local.x.0 - THUMB_SIZE / 2.;
            let f = (local_x / travel).clamp(0., 1.);
            if layout_rtl() { 1. - f } else { f }
        } else {
            let travel = (size.height.0 - THUMB_SIZE).max(1.);
            let local_y = local.y.0 - THUMB_SIZE / 2.;
            1. - (local_y / travel).clamp(0., 1.)
        };
        min + (frac as f64) * (max - min)
    };

    let local_from_event = move |e: &ResponderEvent| -> Point<Points> {
        if let Some(origin) = track_page.get_untracked() {
            point(e.page.x - origin.x, e.page.y - origin.y)
        } else {
            e.location
        }
    };

    let pick_thumb = move |raw: f64| -> usize {
        match props.value.get_untracked() {
            SliderValue::Single(_) => 0,
            SliderValue::Range([a, b]) => {
                if (raw - a).abs() <= (raw - b).abs() {
                    0
                } else {
                    1
                }
            }
        }
    };

    let make_thumb = move |index: usize| {
        let focused = signal(false);
        effect(move || {
            if !focused.get() || props.is_disabled.get() {
                return;
            }
            let bind_delta = move |key: &'static str, kind: &'static str| {
                collection_focus::bind(key, move || {
                    let (min, max, step) = bounds();
                    let cur = match props.value.get_untracked() {
                        SliderValue::Single(v) => v,
                        SliderValue::Range([a, b]) => {
                            if index == 0 {
                                a
                            } else {
                                b
                            }
                        }
                    };
                    let rtl_sign = if props.orientation.get_untracked()
                        == SliderOrientation::Horizontal
                        && layout_rtl()
                    {
                        -1.
                    } else {
                        1.
                    };
                    let next = match kind {
                        "dec" => cur - step * rtl_sign,
                        "inc" => cur + step * rtl_sign,
                        "up" => cur + step,
                        "down" => cur - step,
                        "pageup" => cur + step * 10.,
                        "pagedown" => cur - step * 10.,
                        "home" => min,
                        "end" => max,
                        _ => cur,
                    };
                    emit_step(index, next, true);
                });
            };
            bind_delta("left", "dec");
            bind_delta("right", "inc");
            bind_delta("up", "up");
            bind_delta("down", "down");
            bind_delta("pageup", "pageup");
            bind_delta("pagedown", "pagedown");
            bind_delta("home", "home");
            bind_delta("end", "end");
        });

        let current_val = move || match props.value.get() {
            SliderValue::Single(v) => v,
            SliderValue::Range([a, b]) => {
                if index == 0 {
                    a
                } else {
                    b
                }
            }
        };
        let thumb_label = move || match props.value.get() {
            SliderValue::Single(_) => props.label.get(),
            SliderValue::Range(_) => {
                let suffix = if index == 0 {
                    local("minimum", "最小值")
                } else {
                    local("maximum", "最大值")
                };
                format!("{}, {suffix}", props.label.get()).into()
            }
        };
        let thumb_text = move || {
            if index == 0 {
                formatted_a.get()
            } else {
                formatted_b.get()
            }
        };
        let tip_text = move || {
            if props.is_disabled.get()
                && let Some(msg) = props.disabled_message.get()
            {
                return msg;
            }
            if props.value_display.get() == SliderValueDisplay::Tooltip {
                thumb_text()
            } else {
                SharedString::default()
            }
        };

        view()
            .absolute()
            .size(px(THUMB_SIZE))
            .rounded_full()
            .style_with(move |s| {
                let min = props.min.get();
                let max = props.max.get().max(min);
                let p = progress_of(current_val(), min, max);
                let b = track_bounds.get();
                let horizontal = props.orientation.get() == SliderOrientation::Horizontal;
                let s = s.bg(if props.is_disabled.get() {
                    theme::neutral()
                } else {
                    theme::accent()
                });
                if horizontal {
                    let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
                    let pos = if layout_rtl() {
                        (1. - p) * travel
                    } else {
                        p * travel
                    };
                    s.top(px(0.)).left(px(pos))
                } else {
                    let travel = (b.size.height.0 - THUMB_SIZE).max(0.);
                    let pos = (1. - p) * travel;
                    s.left(px(0.)).top(px(pos))
                }
            })
            .disabled(props.is_disabled)
            .focusable(move || !props.is_disabled.get())
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(2.))
                    .outline_color(theme::focus)
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(thumb_label)
            .accessibility_orientation(move || {
                Some(match props.orientation.get() {
                    SliderOrientation::Horizontal => Axis::Horizontal,
                    SliderOrientation::Vertical => Axis::Vertical,
                })
            })
            .accessibility_value(move || {
                let min = props.min.get();
                let max = props.max.get().max(min);
                Some(AccessibilityValue {
                    min: Some(min as f32),
                    max: Some(max as f32),
                    now: Some(current_val() as f32),
                    text: Some(Arc::from(thumb_text().as_str())),
                })
            })
            .accessibility_actions(move || {
                if props.is_disabled.get() {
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
                let (_min, _max, step) = bounds();
                let cur = match props.value.get_untracked() {
                    SliderValue::Single(v) => v,
                    SliderValue::Range([a, b]) => {
                        if index == 0 {
                            a
                        } else {
                            b
                        }
                    }
                };
                match action {
                    "increment" => emit_step(index, cur + step, true),
                    "decrement" => emit_step(index, cur - step, true),
                    _ => {}
                }
            })
            .tooltip(super::field::tip(tip_text))
    };

    let make_control = move || {
        view()
            .w_full()
            .style_with(move |s| {
                if props.orientation.get() == SliderOrientation::Horizontal {
                    s.flex_row().items_center().gap(px(8.))
                } else {
                    s.flex_col().items_start().gap(px(8.))
                }
            })
            .child(
                view()
                    .relative()
                    .flex_1()
                    .style_with(move |s| {
                        let s = if props.is_disabled.get() {
                            s.opacity(0.5)
                        } else {
                            s
                        };
                        if props.orientation.get() == SliderOrientation::Horizontal {
                            s.w_full().h(px(THUMB_SIZE))
                        } else {
                            s.w(px(THUMB_SIZE)).h(px(VERTICAL_TRACK_HEIGHT))
                        }
                    })
                    .element_ref(&track_ref)
                    .on_layout(move |b: &Bounds<Points>| {
                        track_bounds.set(*b);
                        sync_track_geometry();
                    })
                    .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
                        if !props.is_disabled.get_untracked() {
                            claim.claim();
                        }
                    }))
                    .keep_touches(true)
                    .on_responder_grant(move |e: &ResponderEvent| {
                        if props.is_disabled.get_untracked() {
                            return;
                        }
                        let seq = drag_seq.get().wrapping_add(1);
                        drag_seq.replace(seq);
                        let used_origin = track_page.get_untracked();
                        let size = track_bounds.get_untracked().size;
                        let raw = value_from_local(local_from_event(e), size);
                        let thumb = pick_thumb(raw);
                        active_thumb.set(Some(thumb));
                        let next = compute_updated(thumb, raw);
                        last_drag_value.replace(Some(next));
                        if next != props.value.get_untracked() {
                            cx.emit(SliderEvent::Change(next));
                        }
                        let page_at_grant = e.page;
                        let fut = track_ref.measure();
                        spawn(async move {
                            if let Some(m) = fut.await {
                                track_bounds.set(m.frame);
                                track_page.set(Some(m.page));
                                if drag_seq.get() == seq && used_origin != Some(m.page) {
                                    let local = point(
                                        page_at_grant.x - m.page.x,
                                        page_at_grant.y - m.page.y,
                                    );
                                    let corrected = value_from_local(local, m.frame.size);
                                    let next = compute_updated(thumb, corrected);
                                    let still_dragging = active_thumb.get_untracked().is_some();
                                    if still_dragging {
                                        if last_drag_value.get() != Some(next) {
                                            last_drag_value.replace(Some(next));
                                            if next != props.value.get_untracked() {
                                                cx.emit(SliderEvent::Change(next));
                                            }
                                        }
                                    } else if next != props.value.get_untracked() {
                                        cx.emit(SliderEvent::Change(next));
                                        cx.emit(SliderEvent::ChangeEnd(next));
                                    }
                                }
                            }
                        });
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        let Some(thumb) = active_thumb.get_untracked() else {
                            return;
                        };
                        let size = track_bounds.get_untracked().size;
                        let raw = value_from_local(local_from_event(e), size);
                        let next = compute_updated(thumb, raw);
                        if last_drag_value.get() != Some(next) {
                            last_drag_value.replace(Some(next));
                            cx.emit(SliderEvent::Change(next));
                        }
                    })
                    .on_responder_release(move |e: &ResponderEvent| {
                        if let Some(thumb) = active_thumb.get_untracked() {
                            let size = track_bounds.get_untracked().size;
                            let raw = value_from_local(local_from_event(e), size);
                            let next = compute_updated(thumb, raw);
                            if last_drag_value.get() != Some(next) {
                                last_drag_value.replace(Some(next));
                                if next != props.value.get_untracked() {
                                    cx.emit(SliderEvent::Change(next));
                                }
                            }
                        }
                        active_thumb.set(None);
                        if let Some(final_val) = last_drag_value.replace(None) {
                            cx.emit(SliderEvent::ChangeEnd(final_val));
                        }
                    })
                    .on_responder_terminate(move |_: &ResponderEvent| {
                        drag_seq.replace(drag_seq.get().wrapping_add(1));
                        active_thumb.set(None);
                        last_drag_value.replace(None);
                    })
                    .child(
                        view()
                            .absolute()
                            .pointer_events(PointerEvents::None)
                            .rounded_full()
                            .bg(theme::border)
                            .style_with(move |s| {
                                if props.orientation.get() == SliderOrientation::Horizontal {
                                    s.left(px(THUMB_SIZE / 2.))
                                        .right(px(THUMB_SIZE / 2.))
                                        .top(px((THUMB_SIZE - TRACK_SIZE) / 2.))
                                        .h(px(TRACK_SIZE))
                                } else {
                                    s.top(px(THUMB_SIZE / 2.))
                                        .bottom(px(THUMB_SIZE / 2.))
                                        .left(px((THUMB_SIZE - TRACK_SIZE) / 2.))
                                        .w(px(TRACK_SIZE))
                                }
                            }),
                    )
                    .child(
                        view()
                            .absolute()
                            .pointer_events(PointerEvents::None)
                            .rounded_full()
                            .bg(theme::accent)
                            .style_with(move |s| {
                                let min = props.min.get();
                                let max = props.max.get().max(min);
                                let (p_start, p_end) = match props.value.get() {
                                    SliderValue::Single(v) => (0., progress_of(v, min, max)),
                                    SliderValue::Range([a, b]) => {
                                        (progress_of(a, min, max), progress_of(b, min, max))
                                    }
                                };
                                let b = track_bounds.get();
                                if props.orientation.get() == SliderOrientation::Horizontal {
                                    let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
                                    let left = THUMB_SIZE / 2. + p_start * travel;
                                    let width = ((p_end - p_start) * travel).max(0.);
                                    s.top(px((THUMB_SIZE - TRACK_SIZE) / 2.))
                                        .left(px(left))
                                        .w(px(width))
                                        .h(px(TRACK_SIZE))
                                } else {
                                    let travel = (b.size.height.0 - THUMB_SIZE).max(0.);
                                    let top = THUMB_SIZE / 2. + (1. - p_end) * travel;
                                    let height = ((p_end - p_start) * travel).max(0.);
                                    s.left(px((THUMB_SIZE - TRACK_SIZE) / 2.))
                                        .top(px(top))
                                        .w(px(TRACK_SIZE))
                                        .h(px(height))
                                }
                            }),
                    )
                    .child(make_thumb(0))
                    .child(when(
                        move || matches!(props.value.get(), SliderValue::Range(_)),
                        move || make_thumb(1),
                    )),
            )
            .child(when(
                move || props.value_display.get() == SliderValueDisplay::Text,
                move || {
                    text(move || match props.value.get() {
                        SliderValue::Single(_) => formatted_a.get(),
                        SliderValue::Range(_) => {
                            format!("{} – {}", formatted_a.get(), formatted_b.get()).into()
                        }
                    })
                    .text_size(px(14.))
                    .text_color(theme::foreground)
                },
            ))
    };

    let make_marks = move || {
        when(
            move || {
                !props.marks.get().is_empty()
                    && props.orientation.get() == SliderOrientation::Horizontal
            },
            move || {
                dynamic(move || {
                    let marks = props.marks.get();
                    let mut row = view().flex_row().justify_between().w_full().pt(px(4.));
                    for mark in marks {
                        let lbl = mark
                            .label
                            .unwrap_or_else(|| default_format(mark.value));
                        row = row.child(
                            text(lbl)
                                .text_size(px(12.))
                                .text_color(theme::secondary_foreground),
                        );
                    }
                    row
                })
            },
        )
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
        .status_variant(FieldStatusPlacement::Detached)
        .children(crate::NodeContent::new(move || {
            view().w_full().child(make_control()).child(make_marks())
        }))
}
