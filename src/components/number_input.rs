mod parse;
use super::field::{FieldLabelIds, field_props, local};
use crate::{
    EntryErrorBehavior, FieldSize, InputStatus, InputStatusType, NodeContent, SyncCallbackProp,
    TextEntryEvent, TextEntryHandler, theme,
};
use nsh_core::{
    AccessibilityState, AccessibilityValue, AutoFill, KeyboardType, SubmitBehavior,
    element::{KeyOptions, idiom, input, locale, on_key_with},
    keymap::When,
    platform::Idiom,
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum NumberErrorKind {
    Unreadable,
    Fractional,
    #[prop(rename = "outOfRange")]
    OutOfRange,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct NumberInputEntryError {
    pub kind: NumberErrorKind,
    pub text: SharedString,
    pub value: Option<f64>,
}

field_props!(NumberInputProps {
    pub value: Prop<Option<f64>>,
    pub min: Prop<Option<f64>>,
    pub max: Prop<Option<f64>>,
    pub step: Prop<Option<f64>>,
    #[prop(default)]
    pub size: Prop<FieldSize>,
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    #[prop(default)]
    pub is_integer_only: Prop<bool>,
    /// Publish valid edits as the user types. A rejected draft restores the value at focus.
    #[prop(default)]
    pub is_live: Prop<bool>,
    #[prop(default)]
    pub has_auto_focus: Prop<bool>,
    #[prop(default)]
    pub has_clear: Prop<bool>,
    #[prop(default)]
    pub has_number_steppers: Prop<bool>,
    #[prop(default=true)]
    pub is_wheel_enabled: Prop<bool>,
    pub placeholder: Prop<Option<SharedString>>,
    pub html_name: Prop<Option<SharedString>>,
    pub auto_complete: Prop<Option<SharedString>>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub units: Prop<Option<SharedString>>,
    pub start_icon: Prop<Option<NodeContent>>,
    pub label_icon: Prop<Option<NodeContent>>,
    pub entry_error_behavior: Prop<Option<EntryErrorBehavior>>,
    pub format_value: Prop<Option<SyncCallbackProp<f64, SharedString>>>,
    pub on_focus: Prop<Option<TextEntryHandler>>,
    pub on_blur: Prop<Option<TextEntryHandler>>,
    pub on_key_down: Prop<Option<TextEntryHandler>>,
});
#[derive(Clone, Debug, PartialEq, Event)]
pub enum NumberInputEvent {
    #[args(event)]
    Change(Option<f64>),
    #[args(event)]
    EntryErrorChange(Option<NumberInputEntryError>),
    Enter,
}

#[derive(Clone, Copy, PartialEq)]
struct Limits {
    min: f64,
    max: f64,
    step: f64,
    base: f64,
    integers: bool,
}
impl Limits {
    fn from_props(props: &NumberInputProps) -> Self {
        let integers = props.is_integer_only.get();
        let min = props.min.get().unwrap_or(f64::NEG_INFINITY);
        let max = props.max.get().unwrap_or(f64::INFINITY);
        let step = props
            .step
            .get()
            .filter(|s| s.is_finite() && *s > 0. && (!integers || s.fract() == 0.))
            .unwrap_or(1.);
        Self {
            min: if integers { min.ceil() } else { min },
            max: if integers { max.floor() } else { max },
            step,
            base: if min.is_finite() && (!integers || min.fract() == 0.) {
                min
            } else {
                0.
            },
            integers,
        }
    }
    fn accept(self, text: &SharedString) -> Result<Option<f64>, NumberInputEntryError> {
        if text.trim().is_empty() {
            return Ok(None);
        }
        let value = parse::parse(text, locale());
        let kind = match value {
            None => NumberErrorKind::Unreadable,
            Some(v) if self.integers && v.fract() != 0. => NumberErrorKind::Fractional,
            Some(_) if self.min > self.max => NumberErrorKind::OutOfRange,
            Some(v) => return Ok(Some(v.clamp(self.min, self.max))),
        };
        Err(NumberInputEntryError {
            kind,
            text: text.clone(),
            value,
        })
    }
    fn stepped(self, current: Option<f64>, up: bool) -> Option<f64> {
        if self.min > self.max {
            return None;
        }
        let n = if let Some(n) = current {
            let k = (n - self.base) / self.step;
            let eps = 4. * f64::EPSILON * k.abs().max(1.);
            self.base
                + self.step
                    * if up {
                        (k + eps).floor() + 1.
                    } else {
                        (k - eps).ceil() - 1.
                    }
        } else if up && self.min.is_finite() {
            self.min
        } else if !up && self.max.is_finite() {
            self.max
        } else {
            0.
        };
        let rounded = format!("{n:.12}").parse::<f64>().ok()?;
        let next = rounded.clamp(self.min, self.max);
        (next.is_finite() && Some(next) != current).then_some(next)
    }
}

fn error_message(kind: NumberErrorKind) -> &'static str {
    match kind {
        NumberErrorKind::Unreadable => local("Enter a number.", "请输入数字。"),
        NumberErrorKind::Fractional => local("Enter a whole number.", "请输入整数。"),
        NumberErrorKind::OutOfRange => {
            local("No number fits this range.", "没有符合此范围的数值。")
        }
    }
}

/// Edit a number as a draft and commit it on Enter or blur.
#[component]
pub fn NumberInput(props: NumberInputProps, cx: Scope<NumberInputEvent>) -> impl IntoElement {
    let mut field = props.field();
    let input_group = use_context::<super::input_group::InputGroupState>();
    if let Some(group) = input_group {
        let own_disabled = field.disabled;
        field.disabled = Prop::bind(move || own_disabled.get() || group.disabled.get());
    }
    let effective_size = computed(move || {
        input_group
            .map(|g| g.size.get())
            .unwrap_or_else(|| props.size.get())
    });
    let limits = {
        let props = props.clone();
        computed(move || Limits::from_props(&props))
    };
    let control = element_ref();
    let draft = signal(None::<SharedString>);
    let error = signal(None::<NumberInputEntryError>);
    let focused = signal(false);
    let edit_start = signal(None);
    let last_live = signal(None);
    let composing = signal(false);
    let formatted = signal(SharedString::default());
    let frozen = move || field.disabled.get() || props.is_read_only.get();
    let host = cx.__host();
    let report = move |next: Option<NumberInputEntryError>| {
        if error.get_untracked() != next {
            error.set(next.clone());
            cx.emit(NumberInputEvent::EntryErrorChange(next));
        }
    };
    effect(move || {
        let value = props.value.get();
        let format = props.format_value.get();
        formatted.set(value.map(|v| v.to_string()).unwrap_or_default().into());
        if let (Some(value), Some(format)) = (value, format) {
            let job = format.call(value);
            spawn(async move {
                if let Ok(text) = job.await
                    && props.value.get_untracked() == Some(value)
                {
                    formatted.set(text);
                }
            });
        }
    });
    effect(move || {
        let value = props.value.get();
        // An echo of our own live edit must preserve the draft's formatting and caret.
        if value.is_none() || last_live.get_untracked() != value {
            draft.set(None);
        }
        last_live.set(None);
        report(None);
    });
    effect(move || {
        if frozen() {
            draft.set(None);
            report(None);
        }
    });
    let display = move || {
        draft.get().unwrap_or_else(|| {
            if focused.get() {
                props
                    .value
                    .get()
                    .map(|n| n.to_string())
                    .unwrap_or_default()
                    .into()
            } else {
                formatted.get()
            }
        })
    };
    let write = move |next: Option<f64>| {
        edit_start.set(next);
        draft.set(None);
        report(None);
        if props.value.get_untracked() != next {
            cx.emit(NumberInputEvent::Change(next));
        }
    };
    let commit = move || {
        if frozen() || composing.get_untracked() {
            return;
        }
        if let Some(text) = draft.get_untracked() {
            match limits.get().accept(&text) {
                Err(_) if props.is_live.get() => write(edit_start.get_untracked()),
                Err(rejection) => report(Some(rejection)),
                Ok(None) if props.is_live.get() && !props.has_clear.get() => {
                    write(edit_start.get_untracked());
                }
                Ok(None) if !props.has_clear.get() => {
                    draft.set(None);
                    report(None);
                }
                Ok(n) => write(n),
            }
        }
    };
    let stepped = move |up| {
        let limits = limits.get();
        let current = draft
            .get()
            .and_then(|s| parse::parse(&s, locale()))
            .filter(|n| {
                *n >= limits.min && *n <= limits.max && (!limits.integers || n.fract() == 0.)
            })
            .or_else(|| props.value.get());
        limits.stepped(current, up)
    };
    let event = move |key: Option<&KeyEvent>| {
        TextEntryEvent::snapshot(props.html_name.get(), display(), key, composing.get(), None)
    };
    let step_or_end_draft = move |up, end_when_blocked: bool| {
        if frozen() {
            return;
        }
        if let Some(next) = stepped(up) {
            write(Some(next));
        } else if end_when_blocked && let Some(text) = draft.get_untracked() {
            match limits.get().accept(&text) {
                Ok(Some(n)) => write(Some(n)),
                Ok(None) if props.has_clear.get() => write(None),
                Ok(None) | Err(_) => {
                    draft.set(None);
                    report(None);
                }
            }
        }
    };
    let step = move |up| step_or_end_draft(up, false);
    let dispatch_arrow = move |up: bool, key_event: KeyEvent| {
        if composing.get_untracked() || field.disabled.get_untracked() {
            return;
        }
        let e = event(Some(&key_event));
        let job = props.on_key_down.get_untracked().map(|cb| cb.call(e.clone()));
        spawn(async move {
            if let Some(job) = job {
                let _ = job.await;
            }
            if !e.default_prevented() {
                step_or_end_draft(up, true);
            }
        });
    };
    // Native/Web text inputs swallow ArrowUp/ArrowDown editing keys unless bound
    // via focused KeyOptions (matching Typeahead).
    effect(move || {
        if !focused.get() || composing.get() || field.disabled.get() {
            return;
        }
        for (binding, key, up) in [("up", "ArrowUp", true), ("down", "ArrowDown", false)] {
            let options = KeyOptions {
                when: When::Always,
                for_focus: true,
                repeat: true,
                ..Default::default()
            };
            on_key_with(binding, options, move |_| {
                let mut key_event = KeyEvent::default();
                key_event.key = key.into();
                key_event.code = key.into();
                dispatch_arrow(up, key_event);
            });
        }
    });
    field.status = Prop::bind(move || {
        props.status.get().or_else(|| {
            error.get().map(|e| InputStatus {
                r#type: InputStatusType::Error,
                message: Some(error_message(e.kind).into()),
            })
        })
    });
    let notify = move |handler: Option<TextEntryHandler>, event| {
        if let Some(handler) = handler {
            let job = handler.call(event);
            spawn(async move {
                let _ = job.await;
            });
        }
    };
    let editor = input()
        .element_ref(&control)
        .role(AccessibilityRole::Spinbutton)
        .label(move || field.name())
        .accessibility_state(move || AccessibilityState {
            invalid: field.invalid(),
            disabled: field.disabled.get(),
            ..Default::default()
        })
        .optional_accessibility_description(move || {
            field.description(props.disabled_message.get(), props.is_read_only.get())
        })
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: props.min.get().map(|n| n as f32),
                max: props.max.get().map(|n| n as f32),
                now: props.value.get().map(|n| n as f32),
                text: props
                    .units
                    .get()
                    .map(|unit| format!("{} {unit}", formatted.get()).into()),
            })
        })
        .readonly(frozen)
        .disabled(field.disabled)
        .auto_focus(props.has_auto_focus)
        .select_text_on_focus(true)
        .auto_fill(move || {
            props
                .auto_complete
                .get()
                .as_deref()
                .and_then(AutoFill::parse)
                .unwrap_or_default()
        })
        .keyboard_type(move || {
            if props.is_integer_only.get() {
                KeyboardType::Number
            } else {
                KeyboardType::Decimal
            }
        })
        .submit_behavior(SubmitBehavior::Submit)
        .min_w(px(0.))
        .flex_1()
        .text_color(move || {
            if error.get().is_some() {
                theme::secondary_foreground()
            } else {
                theme::foreground()
            }
        })
        .h(move || effective_size.get().height())
        .text_size(px(14.))
        .value(move || display().to_string())
        .placeholder(move || props.placeholder.get().unwrap_or_default().to_string())
        .on_composition_change(move |e: &nsh_core::element::Composition| composing.set(e.composing))
        .on_change(move |s: &str| {
            if !frozen() {
                draft.set(Some(s.to_owned().into()));
                report(None);
                let bounds = limits.get();
                if props.is_live.get()
                    && !composing.get_untracked()
                    && let Some(value) = parse::parse(s, locale())
                    && value >= bounds.min
                    && value <= bounds.max
                    && (!bounds.integers || value.fract() == 0.)
                    && props.value.get_untracked() != Some(value)
                {
                    last_live.set(Some(value));
                    cx.emit(NumberInputEvent::Change(Some(value)));
                }
            }
        })
        .on_focus(move || {
            edit_start.set(props.value.get_untracked());
            focused.set(true);
            notify(props.on_focus.get(), event(None));
        })
        .on_blur(move || {
            let e = event(None);
            composing.set(false);
            commit();
            focused.set(false);
            notify(props.on_blur.get(), e);
        })
        .on_submit(move |_: &str| {
            if !composing.get() && !field.disabled.get() {
                commit();
                cx.emit(NumberInputEvent::Enter);
            }
        })
        .on_key_down(move |key: &KeyEvent| {
            if composing.get() || field.disabled.get() {
                return;
            }
            if matches!(key.key.as_ref(), "ArrowUp" | "ArrowDown" | "up" | "down")
                && key.modifiers == Default::default()
            {
                return;
            }
            let e = event(Some(key));
            if let Some(cb) = props.on_key_down.get() {
                let job = cb.call(e);
                spawn(async move {
                    let _ = job.await;
                });
            }
        })
        .on_wheel(move |e: &nsh_core::WheelEvent| {
            let dy = e.delta.points(px(16.)).y.0;
            if dy != 0.
                && focused.get()
                && props.is_wheel_enabled.get()
                && e.modifiers == Default::default()
            {
                step_or_end_draft(dy < 0., true);
            }
        });
    let stepper = move |up| {
        view()
            .items_center()
            .justify_center()
            .text_color(theme::foreground)
            .role(AccessibilityRole::Button)
            .label(move || {
                format!(
                    "{} {}",
                    if up {
                        local("Increase", "增加")
                    } else {
                        local("Decrease", "减少")
                    },
                    props.label.get()
                )
            })
            .disabled(move || frozen() || stepped(up).is_none())
            .on_press(move || step(up))
            .child(
                crate::icon(if up {
                    "numberInput:stepperUp"
                } else {
                    "numberInput:stepperDown"
                })
                .size(crate::IconSize::Xsm),
            )
    };
    let row = view()
        .flex_row()
        .gap(px(4.))
        .items_center()
        .px(px(8.))
        .rounded(if input_group.is_some() {
            px(0.)
        } else {
            px(10.)
        })
        .border_1()
        .border_color(move || field.status_color())
        .bg(theme::surface)
        .text_color(theme::foreground)
        .child(super::chat::slot(props.start_icon, host, "startIcon"))
        .child(editor)
        .child(when(
            move || props.units.get().is_some(),
            move || {
                text(move || props.units.get().unwrap_or_default())
                    .text_color(theme::secondary_foreground)
            },
        ))
        .child(when(
            move || props.has_clear.get() && !frozen() && !display().is_empty(),
            move || {
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(move || format!("{} {}", local("Clear", "清除"), props.label.get()))
                    .on_press(move || {
                        write(None);
                        control.focus();
                    })
                    .child(crate::icon("close").size(crate::IconSize::Sm))
            },
        ))
        .child(field.indicator())
        .child(when(
            move || {
                props.has_number_steppers.get()
                    && !props.is_read_only.get()
                    && !matches!(idiom(), Idiom::Phone | Idiom::Pad)
            },
            move || view().child(stepper(true)).child(stepper(false)),
        ));
    field.wrap(
        row,
        move || control.focus(),
        Some(props.label_icon),
        FieldLabelIds::default(),
        host,
    )
}
