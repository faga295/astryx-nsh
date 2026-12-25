use super::{
    checkbox_list::wrap_group_field,
    collection_focus,
    field::{FieldParts, local, tip},
    interaction::{self, DisabledTabStop, FocusRingTone},
};
use crate::{FieldStatusPlacement, InputStatus, InputStatusType, SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityActionDef, AccessibilityState, AccessibilityValue, KeyCapture, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, layout_rtl, measure_text},
    geometry::Axis,
    keymap::Keystroke,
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
    if !num.is_finite() {
        return 0;
    }
    let abs = num.abs();
    if abs > 0.0 && abs < 1.0 {
        let exp = format!("{abs:e}");
        if let Some((mantissa, exponent)) = exp.split_once("e-")
            && let Ok(pow) = exponent.parse::<usize>()
        {
            let mantissa_decimals = mantissa.split('.').nth(1).map_or(0, str::len);
            return (mantissa_decimals + pow).min(20);
        }
    }
    let s = format!("{num}");
    s.split('.').nth(1).map_or(0, str::len).min(20)
}

fn offset_by_steps(value: f64, count: f64, step: f64) -> f64 {
    let offset = value + count * step;
    let precision =
        decimal_precision(value).max(decimal_precision(step) + decimal_precision(count));
    if precision > 20 || !offset.is_finite() {
        return offset;
    }
    let rounded = format!("{offset:.precision$}")
        .parse::<f64>()
        .unwrap_or(offset);
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn sibling_limit(low: f64, high: f64, thumb_index: usize, min_steps: u32, step: f64) -> f64 {
    if thumb_index == 0 {
        offset_by_steps(high, -(min_steps as f64), step)
    } else {
        offset_by_steps(low, min_steps as f64, step)
    }
}

fn sanitize_bounds(raw_min: f64, raw_max: f64, raw_step: f64) -> (f64, f64, f64) {
    let min = if raw_min.is_finite() { raw_min } else { 0.0 };
    let max = if raw_max.is_finite() {
        raw_max.max(min)
    } else {
        (min + 100.0).max(min)
    };
    let step = if raw_step.is_finite() && raw_step > 0.0 {
        raw_step
    } else {
        1.0
    };
    (min, max, step)
}

fn sanitize_value(val: SliderValue, min: f64, max: f64) -> SliderValue {
    let clean = |v: f64| if v.is_finite() { v.clamp(min, max) } else { min };
    match val {
        SliderValue::Single(v) => SliderValue::Single(clean(v)),
        SliderValue::Range([a, b]) => {
            let a = clean(a);
            let b = clean(b);
            SliderValue::Range([a.min(b), a.max(b)])
        }
    }
}

pub(crate) fn snap_to_step(val: f64, min: f64, max: f64, step: f64) -> f64 {
    let (min, max, _) = sanitize_bounds(min, max, 1.0);
    let clamped = if val.is_finite() {
        val.clamp(min, max)
    } else {
        min
    };
    if !step.is_finite() || step <= 0. {
        return clamped;
    }
    let steps = ((clamped - min) / step).round();
    let snapped = (min + steps * step).clamp(min, max);
    let prec = decimal_precision(min).max(decimal_precision(step));
    let rounded = format!("{snapped:.prec$}")
        .parse::<f64>()
        .unwrap_or(snapped);
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn progress_of(val: f64, min: f64, max: f64) -> f32 {
    if !val.is_finite() || !max.is_finite() || !min.is_finite() || (max - min).abs() < f64::EPSILON
    {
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

fn sample_widest_values(min: f64, max: f64, step: f64) -> Vec<f64> {
    if !max.is_finite() || !min.is_finite() || max <= min || !step.is_finite() || step <= 0. {
        return vec![min, max];
    }
    let steps = ((max - min) / step).round();
    if steps.is_finite() && steps >= 0. && steps <= 200. {
        let count = steps as usize;
        (0..=count)
            .map(|i| snap_to_step(min + (i as f64) * step, min, max, step))
            .collect()
    } else {
        vec![
            min,
            snap_to_step((min + step).min(max), min, max, step),
            snap_to_step((max - step).max(min), min, max, step),
            max,
        ]
    }
}

/// Accessible single-thumb or range slider with keyboard, pointer drag, marks, and formatted value output.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let track_bounds = signal(Bounds::<Points>::default());
    let active_thumb = signal(None::<usize>);
    let thumb_refs = [element_ref(), element_ref()];
    let drag_start_local = stored(Point::<Points>::default());
    let drag_undecided = stored(false);
    let drag_changed = stored(false);
    let last_drag_value = stored(None::<SliderValue>);
    let bounds_seq = stored(0_u64);
    let value_seq = stored(0_u64);
    let formatted_a = signal(SharedString::default());
    let formatted_b = signal(SharedString::default());
    let formatted_min = signal(SharedString::default());
    let formatted_max = signal(SharedString::default());
    let formatted_widest = signal(SharedString::default());

    let field = FieldParts {
        form: super::form_layout::defaults(),
        label: props.label,
        description: props.description,
        hidden: props.is_label_hidden,
        optional: props.is_optional,
        required: props.is_required,
        disabled: props.is_disabled,
        help: props.label_tooltip,
        width: props.width,
        container_class: Prop::default(),
        container_style: Prop::default(),
        status: props.status,
        placement: Prop::from(FieldStatusPlacement::Detached),
    };

    let bounds = move || {
        sanitize_bounds(
            props.min.get_untracked(),
            props.max.get_untracked(),
            props.step.get_untracked(),
        )
    };

    let tracked_bounds = move || {
        sanitize_bounds(props.min.get(), props.max.get(), props.step.get())
    };

    // Bounds & widest-label sampling effect: only runs when min/max/step/format_value change,
    // never on every value step, with generation guard against stale async replies.
    effect(move || {
        let (min, max, step) = tracked_bounds();
        let fmt = props.format_value.get();
        let my_seq = bounds_seq.get().wrapping_add(1);
        bounds_seq.replace(my_seq);

        if let Some(ref f) = fmt {
            let edge_samples = [
                min,
                max,
                snap_to_step((min + step).min(max), min, max, step),
                snap_to_step((max - step).max(min), min, max, step),
            ];
            let fmin = f.call(edge_samples[0]);
            let fmax = f.call(edge_samples[1]);
            let f_lo = f.call(edge_samples[2]);
            let f_hi = f.call(edge_samples[3]);
            spawn(async move {
                let mut best = SharedString::default();
                let mut best_w = 0.0_f32;
                let mut consider = |s: SharedString| {
                    let w = measure_text("400 14px system-ui", &s).0;
                    if w > best_w {
                        best_w = w;
                        best = s;
                    }
                };
                let r_min = fmin.await.ok();
                let r_max = fmax.await.ok();
                let r_lo = f_lo.await.ok();
                let r_hi = f_hi.await.ok();
                if bounds_seq.get() != my_seq {
                    return;
                }
                if let Some(s) = r_min {
                    formatted_min.set(s.clone());
                    consider(s);
                }
                if let Some(s) = r_max {
                    formatted_max.set(s.clone());
                    consider(s);
                }
                if let Some(s) = r_lo {
                    consider(s);
                }
                if let Some(s) = r_hi {
                    consider(s);
                }
                if !best.is_empty() {
                    formatted_widest.set(best);
                }
            });
        } else {
            formatted_min.set(default_format(min));
            formatted_max.set(default_format(max));
            let samples = sample_widest_values(min, max, step);
            let mut widest = default_format(max);
            let mut widest_px = measure_text("400 14px system-ui", &widest).0;
            for sample_val in &samples {
                let s = default_format(*sample_val);
                let w = measure_text("400 14px system-ui", &s).0;
                if w > widest_px {
                    widest_px = w;
                    widest = s;
                }
            }
            formatted_widest.set(widest);
        }
    });

    // Active value formatting effect: keeps prior formatted text while async formatter runs
    // (never flashing raw unformatted numbers) and checks generation guard before writing.
    effect(move || {
        let (min, max, _) = tracked_bounds();
        let val = sanitize_value(props.value.get(), min, max);
        let fmt = props.format_value.get();
        let my_seq = value_seq.get().wrapping_add(1);
        value_seq.replace(my_seq);

        match val {
            SliderValue::Single(v) => {
                if let Some(f) = fmt {
                    let fut = f.call(v);
                    spawn(async move {
                        if let Ok(s) = fut.await
                            && value_seq.get() == my_seq
                        {
                            formatted_a.set(s);
                        }
                    });
                } else {
                    formatted_a.set(default_format(v));
                }
            }
            SliderValue::Range([a, b]) => {
                if let Some(f) = fmt {
                    let fa = f.call(a);
                    let fb = f.call(b);
                    spawn(async move {
                        let (ra, rb) = (fa.await.ok(), fb.await.ok());
                        if value_seq.get() != my_seq {
                            return;
                        }
                        if let Some(sa) = ra {
                            formatted_a.set(sa);
                        }
                        if let Some(sb) = rb {
                            formatted_b.set(sb);
                        }
                    });
                } else {
                    formatted_a.set(default_format(a));
                    formatted_b.set(default_format(b));
                }
            }
        }
    });

    let compute_updated = move |thumb_index: usize, raw_target: f64, snap: bool| -> SliderValue {
        let (min, max, step) = bounds();
        let min_steps = props.min_steps_between_thumbs.get_untracked();
        let clamped = if raw_target.is_finite() {
            raw_target.clamp(min, max)
        } else {
            min
        };
        let candidate = if snap {
            snap_to_step(clamped, min, max, step)
        } else {
            clamped
        };
        match sanitize_value(props.value.get_untracked(), min, max) {
            SliderValue::Single(_) => SliderValue::Single(candidate),
            SliderValue::Range([low, high]) => {
                if thumb_index == 0 {
                    let limit = sibling_limit(low, high, 0, min_steps, step).clamp(min, max);
                    let next_low = candidate.min(limit).clamp(min, max);
                    SliderValue::Range([next_low, high])
                } else {
                    let limit = sibling_limit(low, high, 1, min_steps, step).clamp(min, max);
                    let next_high = candidate.max(limit).clamp(min, max);
                    SliderValue::Range([low, next_high])
                }
            }
        }
    };

    let emit_step = move |thumb_index: usize, raw_target: f64, snap: bool, commit: bool| {
        if props.is_disabled.get_untracked() {
            return;
        }
        let next = compute_updated(thumb_index, raw_target, snap);
        if next != props.value.get_untracked() {
            cx.emit(SliderEvent::Change(next));
            if commit {
                cx.emit(SliderEvent::ChangeEnd(next));
            }
        }
    };

    // ResponderEvent.location is already in the track view's local coordinate space (0..size),
    // matching `nsh-base`'s Slider. Computing from `e.location` + `e.gesture.delta` avoids
    // viewport-vs-parent origin mismatch on Web WASM (#105).
    let value_from_local = move |local_pos: Point<Points>| -> (f64, bool) {
        let b = track_bounds.get_untracked();
        let (min, max, _step) = bounds();
        let horizontal = props.orientation.get_untracked() == SliderOrientation::Horizontal;
        let frac = if horizontal {
            let travel = (b.size.width.0 - THUMB_SIZE).max(1.);
            let local_x = local_pos.x.0 - THUMB_SIZE / 2.;
            let f = (local_x / travel).clamp(0., 1.);
            if layout_rtl() { 1. - f } else { f }
        } else {
            let travel = (b.size.height.0 - THUMB_SIZE).max(1.);
            let local_y = local_pos.y.0 - THUMB_SIZE / 2.;
            1. - (local_y / travel).clamp(0., 1.)
        };
        if frac >= 1. - 1e-6 {
            (max, false)
        } else if frac <= 1e-6 {
            (min, false)
        } else {
            (min + (frac as f64) * (max - min), true)
        }
    };

    let thumb_local_pos = move |index: usize| -> Point<Points> {
        let b = track_bounds.get_untracked();
        let (min, max, _step) = bounds();
        let val = match props.value.get_untracked() {
            SliderValue::Single(v) => v,
            SliderValue::Range([a, b]) => {
                if index == 0 {
                    a
                } else {
                    b
                }
            }
        };
        let p = progress_of(val, min, max);
        if props.orientation.get_untracked() == SliderOrientation::Horizontal {
            let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
            let pos = if layout_rtl() {
                (1. - p) * travel
            } else {
                p * travel
            };
            Point::new(px(THUMB_SIZE / 2. + pos), px(THUMB_SIZE / 2.))
        } else {
            let travel = (b.size.height.0 - THUMB_SIZE).max(0.);
            let pos = (1. - p) * travel;
            Point::new(px(THUMB_SIZE / 2.), px(THUMB_SIZE / 2. + pos))
        }
    };

    let pick_thumb = move |raw: f64| -> usize {
        match props.value.get_untracked() {
            SliderValue::Single(_) => 0,
            SliderValue::Range([a, b]) => {
                let da = (raw - a).abs();
                let db = (raw - b).abs();
                if (da - db).abs() < f64::EPSILON {
                    if raw > b { 1 } else { 0 }
                } else if da < db {
                    0
                } else {
                    1
                }
            }
        }
    };

    let move_drag = move |e: &ResponderEvent| {
        let Some(mut thumb) = active_thumb.get_untracked() else {
            return;
        };
        let start = drag_start_local.get();
        let current_local = Point::new(
            px(start.x.0 + e.gesture.delta.x.0),
            px(start.y.0 + e.gesture.delta.y.0),
        );
        let (raw, should_snap) = value_from_local(current_local);
        let (min, max, _) = bounds();
        let prev = last_drag_value
            .get()
            .unwrap_or_else(|| sanitize_value(props.value.get_untracked(), min, max));
        if drag_undecided.get()
            && let SliderValue::Range([a, b]) = prev
            && (a - b).abs() < f64::EPSILON
        {
            let candidate = if raw < a { 0 } else { 1 };
            let trial = compute_updated(candidate, raw, should_snap);
            if trial != prev {
                thumb = candidate;
                drag_undecided.replace(false);
                active_thumb.set(Some(thumb));
                thumb_refs[thumb].focus();
            } else {
                return;
            }
        }
        let next = compute_updated(thumb, raw, should_snap);
        if prev != next {
            drag_changed.replace(true);
            last_drag_value.replace(Some(next));
            cx.emit(SliderEvent::Change(next));
        }
    };

    let end_drag = move |commit: bool| {
        active_thumb.set(None);
        drag_undecided.replace(false);
        let changed = drag_changed.replace(false);
        let final_val = last_drag_value.replace(None);
        if commit && changed {
            if let Some(val) = final_val {
                cx.emit(SliderEvent::ChangeEnd(val));
            }
        }
    };

    let is_invalid = move || {
        props
            .status
            .get()
            .is_some_and(|s| s.r#type == InputStatusType::Error)
    };

    let thumb_description = move || {
        let base = field.description(None, false);
        interaction::disabled_accessibility_description(
            props.is_disabled.get(),
            props.disabled_message.get(),
            base,
        )
    };

    let make_thumb = move |index: usize| {
        let focused = signal(false);
        let hovered = signal(false);
        let is_dragging = move || active_thumb.get() == Some(index);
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
                    let should_snap = !matches!(kind, "home" | "end");
                    emit_step(index, next, should_snap, true);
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
        let tip_open = signal(false);
        let tip_visible = move || {
            !tip_text().is_empty() && (is_dragging() || tip_open.get())
        };

        let enabled_keys = || {
            KeyCapture::keys(
                [
                    "left", "right", "up", "down", "pageup", "pagedown", "home", "end",
                ]
                .map(|k| Keystroke::parse_with(k, false).expect("valid slider key")),
            )
        };
        let is_disabled = move || props.is_disabled.get();

        let thumb = interaction::apply_disabled_contract_with_keys(
            view(),
            is_disabled,
            DisabledTabStop::Focusable,
            enabled_keys,
        );

        thumb
            .element_ref(&thumb_refs[index])
            .absolute()
            .size(px(THUMB_SIZE))
            .rounded_full()
            .cursor(move || {
                if props.is_disabled.get() {
                    Cursor::Default
                } else if is_dragging() {
                    Cursor::Grabbing
                } else {
                    Cursor::Grab
                }
            })
            .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
                if !props.is_disabled.get_untracked() {
                    claim.claim();
                }
            }))
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                if props.is_disabled.get_untracked() {
                    return;
                }
                let (min, max, _) = bounds();
                let now = sanitize_value(props.value.get_untracked(), min, max);
                let undecided =
                    matches!(now, SliderValue::Range([a, b]) if (a - b).abs() < f64::EPSILON);
                drag_start_local.replace(thumb_local_pos(index));
                drag_undecided.replace(undecided);
                drag_changed.replace(false);
                active_thumb.set(Some(index));
                last_drag_value.replace(Some(now));
                thumb_refs[index].focus();
            })
            .on_responder_move(move |e: &ResponderEvent| move_drag(e))
            .on_responder_release(move |_: &ResponderEvent| end_drag(true))
            .on_responder_terminate(move |_: &ResponderEvent| end_drag(false))
            .style_with(move |s| {
                let (min, max, _) = tracked_bounds();
                let p = progress_of(current_val(), min, max);
                let b = track_bounds.get();
                let horizontal = props.orientation.get() == SliderOrientation::Horizontal;
                let bg = if props.is_disabled.get() {
                    theme::adaptive(
                        "astryx-background-muted",
                        AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
                    )
                } else if is_dragging() {
                    theme::button_pressed(theme::accent())
                } else if hovered.get() {
                    theme::button_overlay(theme::accent(), "astryx-slider-thumb-hover", 0.15)
                } else {
                    theme::accent()
                };
                let s = theme::transition_surface(s, theme::MotionSpec::FAST).bg(bg);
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
            .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
            .on_mouse_enter(move |_: &nsh_core::MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &nsh_core::MouseEvent| hovered.set(false))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(thumb_label)
            .optional_accessibility_description(thumb_description)
            .accessibility_state(move || AccessibilityState {
                invalid: is_invalid(),
                ..AccessibilityState::default()
            })
            .accessibility_orientation(move || {
                Some(match props.orientation.get() {
                    SliderOrientation::Horizontal => Axis::Horizontal,
                    SliderOrientation::Vertical => Axis::Vertical,
                })
            })
            .accessibility_value(move || {
                let (min, max, step) = tracked_bounds();
                let min_steps = props.min_steps_between_thumbs.get();
                let clean = sanitize_value(props.value.get(), min, max);
                let (aria_min, aria_max, now) = match clean {
                    SliderValue::Single(v) => (min, max, v),
                    SliderValue::Range([low, high]) => {
                        if index == 0 {
                            let limit = sibling_limit(low, high, 0, min_steps, step).clamp(min, max);
                            (min, limit, low)
                        } else {
                            let limit = sibling_limit(low, high, 1, min_steps, step).clamp(min, max);
                            (limit, max, high)
                        }
                    }
                };
                Some(AccessibilityValue {
                    min: Some(aria_min as f32),
                    max: Some(aria_max as f32),
                    now: Some(now as f32),
                    text: Some(Arc::from(thumb_text().as_str())),
                    ..Default::default()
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
                    "increment" => emit_step(index, cur + step, true, true),
                    "decrement" => emit_step(index, cur - step, true, true),
                    _ => {}
                }
            })
            .tooltip(
                tip(tip_text)
                    .placement(move || match props.orientation.get() {
                        SliderOrientation::Vertical => Placement::Left,
                        SliderOrientation::Horizontal => Placement::Top,
                    })
                    .open(move || Some(tip_visible()))
                    .on_open_change(move |event: &nsh_base::TooltipEvent| {
                        if let nsh_base::TooltipEvent::OpenChange(open, _) = event {
                            tip_open.set(*open);
                        }
                    }),
            )
    };

    let mark_filled = move |mark_val: f64| -> bool {
        match props.value.get() {
            SliderValue::Single(v) => mark_val <= v + f64::EPSILON,
            SliderValue::Range([a, b]) => {
                mark_val >= a - f64::EPSILON && mark_val <= b + f64::EPSILON
            }
        }
    };

    let make_track_ticks = move || {
        when(
            move || !props.marks.get().is_empty(),
            move || {
                dynamic(move || {
                    let marks = props.marks.get();
                    let (min, max, _) = tracked_bounds();
                    let horizontal = props.orientation.get() == SliderOrientation::Horizontal;
                    let b = track_bounds.get();
                    let mut layer = view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true);
                    for mark in marks {
                        let p = progress_of(mark.value, min, max);
                        let filled = mark_filled(mark.value);
                        let tick = view()
                            .absolute()
                            .rounded_full()
                            .bg(if filled {
                                theme::accent()
                            } else {
                                theme::track()
                            })
                            .style_with(move |s| {
                                if horizontal {
                                    let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
                                    let pos = if layout_rtl() {
                                        (1. - p) * travel
                                    } else {
                                        p * travel
                                    };
                                    s.w(px(2.))
                                        .h(px(8.))
                                        .left(px(THUMB_SIZE / 2. + pos - 1.))
                                        .top(px((THUMB_SIZE - 8.) / 2.))
                                } else {
                                    let travel = (b.size.height.0 - THUMB_SIZE).max(0.);
                                    let pos = (1. - p) * travel;
                                    s.w(px(8.))
                                        .h(px(2.))
                                        .top(px(THUMB_SIZE / 2. + pos - 1.))
                                        .left(px((THUMB_SIZE - 8.) / 2.))
                                }
                            });
                        layer = layer.child(tick);
                    }
                    layer
                })
            },
        )
    };

    let make_mark_labels = move |horizontal_mode: bool| {
        when(
            move || {
                props
                    .marks
                    .get()
                    .iter()
                    .any(|m| m.label.as_ref().is_some_and(|s| !s.is_empty()))
                    && (props.orientation.get() == SliderOrientation::Horizontal) == horizontal_mode
            },
            move || {
                dynamic(move || {
                    let marks = props.marks.get();
                    let (min, max, _) = tracked_bounds();
                    let b = track_bounds.get();
                    let mut container = if horizontal_mode {
                        view().relative().w_full().h(px(20.)).mt(px(4.))
                    } else {
                        view()
                            .relative()
                            .h(px(VERTICAL_TRACK_HEIGHT))
                            .min_w(px(36.))
                    };
                    for mark in marks {
                        let Some(lbl) = mark.label.filter(|s| !s.is_empty()) else {
                            continue;
                        };
                        let val = mark.value;
                        let p = progress_of(val, min, max);
                        let label_node = interaction::non_button_pointer_activate(
                            view(),
                            move || props.is_disabled.get(),
                            move |_| {
                                let (min, max, _) = bounds();
                                let thumb = pick_thumb(val);
                                thumb_refs[thumb].focus();
                                let should_snap =
                                    (val - max).abs() > f64::EPSILON && (val - min).abs() > f64::EPSILON;
                                emit_step(thumb, val, should_snap, true);
                            },
                        );
                        let label_node =
                            interaction::interactive_cursor(label_node, move || {
                                !props.is_disabled.get()
                            })
                            .absolute()
                            .style_with(move |s| {
                                if horizontal_mode {
                                    let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
                                    let pos = if layout_rtl() {
                                        (1. - p) * travel
                                    } else {
                                        p * travel
                                    };
                                    s.top(px(0.))
                                        .left(px(THUMB_SIZE / 2. + pos))
                                        .translate_x(relative(-0.5))
                                } else {
                                    let travel = (b.size.height.0 - THUMB_SIZE).max(0.);
                                    let pos = (1. - p) * travel;
                                    s.left(px(4.))
                                        .top(px(THUMB_SIZE / 2. + pos))
                                        .translate_y(relative(-0.5))
                                }
                            })
                            .child(
                                text(lbl)
                                    .whitespace_nowrap()
                                    .text_size(px(12.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .text_color(theme::secondary_foreground),
                            );
                        container = container.child(label_node);
                    }
                    container
                })
            },
        )
    };

    let reserved_text_width = move || {
        let min_s = formatted_min.get();
        let max_s = formatted_max.get();
        let widest_s = formatted_widest.get();
        let cur_a = formatted_a.get();
        let cur_b = formatted_b.get();
        let sample = match props.value.get() {
            SliderValue::Single(_) => {
                let w_min = measure_text("400 14px system-ui", &min_s).0;
                let w_max = measure_text("400 14px system-ui", &max_s).0;
                let w_wide = measure_text("400 14px system-ui", &widest_s).0;
                let w_cur = measure_text("400 14px system-ui", &cur_a).0;
                w_min.max(w_max).max(w_wide).max(w_cur)
            }
            SliderValue::Range(_) => {
                let r1 = format!("{min_s} – {max_s}");
                let r2 = format!("{max_s} – {max_s}");
                let r3 = format!("{widest_s} – {widest_s}");
                let r4 = format!("{cur_a} – {cur_b}");
                measure_text("400 14px system-ui", &r1)
                    .0
                    .max(measure_text("400 14px system-ui", &r2).0)
                    .max(measure_text("400 14px system-ui", &r3).0)
                    .max(measure_text("400 14px system-ui", &r4).0)
            }
        };
        px(sample.ceil().max(20.0) + 4.0)
    };

    let make_track = move || {
        let track = interaction::interactive_cursor(view(), move || !props.is_disabled.get());
        track
            .relative()
            .style_with(move |s| {
                let s = if props.is_disabled.get() {
                    s.opacity(0.5)
                } else {
                    s
                };
                if props.orientation.get() == SliderOrientation::Horizontal {
                    s.flex_1().min_w(px(0.)).w_full().h(px(THUMB_SIZE))
                } else {
                    s.w(px(THUMB_SIZE)).h(px(VERTICAL_TRACK_HEIGHT))
                }
            })
            .on_layout(move |b: &Bounds<Points>| track_bounds.set(*b))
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
                drag_start_local.replace(e.location);
                drag_undecided.replace(false);
                let (raw, should_snap) = value_from_local(e.location);
                let thumb = pick_thumb(raw);
                active_thumb.set(Some(thumb));
                thumb_refs[thumb].focus();
                let prev = props.value.get_untracked();
                let next = compute_updated(thumb, raw, should_snap);
                let changed = next != prev;
                drag_changed.replace(changed);
                last_drag_value.replace(Some(next));
                if changed {
                    cx.emit(SliderEvent::Change(next));
                }
            })
            .on_responder_move(move |e: &ResponderEvent| move_drag(e))
            .on_responder_release(move |_: &ResponderEvent| end_drag(true))
            .on_responder_terminate(move |_: &ResponderEvent| end_drag(false))
            .child(
                view()
                    .absolute()
                    .rounded_full()
                    .pointer_events(PointerEvents::None)
                    .bg(theme::track)
                    .style_with(move |s| {
                        if props.orientation.get() == SliderOrientation::Horizontal {
                            s.left(px(0.))
                                .right(px(0.))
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
                    .rounded_full()
                    .pointer_events(PointerEvents::None)
                    .bg(theme::accent)
                    .style_with(move |s| {
                        let (min, max, _) = tracked_bounds();
                        let (p_start, p_end) = match sanitize_value(props.value.get(), min, max) {
                            SliderValue::Single(v) => (0., progress_of(v, min, max)),
                            SliderValue::Range([a, b]) => {
                                (progress_of(a, min, max), progress_of(b, min, max))
                            }
                        };
                        let b = track_bounds.get();
                        if props.orientation.get() == SliderOrientation::Horizontal {
                            let travel = (b.size.width.0 - THUMB_SIZE).max(0.);
                            let (left, width) = if layout_rtl() {
                                let start_x = THUMB_SIZE / 2. + (1. - p_end) * travel;
                                let width = ((p_end - p_start) * travel).max(0.);
                                (start_x, width)
                            } else {
                                let start_x = THUMB_SIZE / 2. + p_start * travel;
                                let width = ((p_end - p_start) * travel).max(0.);
                                (start_x, width)
                            };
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
            .child(make_track_ticks())
            .child(make_thumb(0))
            .child(when(
                move || matches!(props.value.get(), SliderValue::Range(_)),
                move || make_thumb(1),
            ))
    };

    let make_control = move || {
        view()
            .w_full()
            .role(move || {
                if matches!(props.value.get(), SliderValue::Range(_)) {
                    AccessibilityRole::Group
                } else {
                    AccessibilityRole::None
                }
            })
            .optional_label(move || {
                matches!(props.value.get(), SliderValue::Range(_)).then(|| props.label.get())
            })
            .style_with(move |s| {
                if props.orientation.get() == SliderOrientation::Horizontal {
                    s.flex_row().items_start().gap(px(8.))
                } else {
                    s.flex_col().items_start().gap(px(8.))
                }
            })
            .child(
                view()
                    .style_with(move |s| {
                        if props.orientation.get() == SliderOrientation::Horizontal {
                            s.flex_1().min_w(px(0.)).w_full().flex_col()
                        } else {
                            s.flex_row().items_start()
                        }
                    })
                    .child(when(
                        move || props.orientation.get() == SliderOrientation::Horizontal,
                        || {
                            view()
                                .h(px(0.))
                                .w(px(192.))
                                .max_w(relative(1.))
                                .pointer_events(PointerEvents::None)
                                .accessibility_elements_hidden(true)
                        },
                    ))
                    .child(make_track())
                    .child(make_mark_labels(true))
                    .child(make_mark_labels(false)),
            )
            .child(when(
                move || props.value_display.get() == SliderValueDisplay::Text,
                move || {
                    view()
                        .min_w(reserved_text_width)
                        .flex_shrink_0()
                        .items_end()
                        .justify_center()
                        .h(px(THUMB_SIZE))
                        .child(
                            text(move || match props.value.get() {
                                SliderValue::Single(_) => formatted_a.get(),
                                SliderValue::Range(_) => {
                                    format!("{} – {}", formatted_a.get(), formatted_b.get()).into()
                                }
                            })
                            .whitespace_nowrap()
                            .text_size(px(14.))
                            .line_height(LineHeight::Points(px(20.)))
                            .text_color(theme::foreground),
                        )
                },
            ))
    };

    wrap_group_field(field, make_control(), cx.__host())
}
