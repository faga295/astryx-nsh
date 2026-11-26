//! A controlled Astryx Neutral checkbox and its supporting field content.

use std::{cell::Cell, fmt, future::Future, pin::Pin, rc::Rc};

use crate::theme;
use nsh_base::tooltip;
use nsh_core::{
    Checked, LineHeight,
    element::{
        Arg, ImageSrc, IntoProp, JsHost, JsIn, JsOwned, Owner, PropError, Reactive, Spawned, Svg,
        TsTypes,
    },
    geometry::rems,
    keymap::Keystroke,
    platform::Os,
    prelude::*,
};

const CHECK_MARK: &str = concat!(
    "<path d='M8.5 2.5L4 7.5L1.5 5' stroke='currentColor' stroke-width='1.5' ",
    "fill='none' stroke-linecap='round' stroke-linejoin='round'/>",
);

const MIXED_MARK: &str = "<rect width='12' height='2' rx='1' fill='currentColor'/>";

/// The value owned by the application.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CheckboxInputValue {
    /// No selection.
    #[default]
    Unchecked,
    /// Selected.
    Checked,
    /// Some of the choices in a group are selected.
    Indeterminate,
}

impl From<bool> for CheckboxInputValue {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

impl JsValue for CheckboxInputValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "boolean | \"indeterminate\"".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(checked) = value.as_bool() {
            Ok(checked.into())
        } else if value.as_string().as_deref() == Some("indeterminate") {
            Ok(Self::Indeterminate)
        } else {
            Err(value.expected("a boolean or \"indeterminate\""))
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Unchecked => false.to_js(host),
            Self::Checked => true.to_js(host),
            Self::Indeterminate => "indeterminate".to_owned().to_js(host),
        }
    }
}

/// The indicator size. The row grows when its content needs more room.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CheckboxInputSize {
    /// A 20-point indicator.
    Sm,
    /// The default 24-point indicator.
    #[default]
    Md,
}

impl CheckboxInputSize {
    fn side(self) -> Points {
        px(match self {
            Self::Sm => 20.0,
            Self::Md => 24.0,
        })
    }

    fn mark(self) -> Points {
        px(match self {
            Self::Sm => 12.0,
            Self::Md => 14.0,
        })
    }
}

/// A field width expressed in points, percentages, or root font units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckboxInputWidth(DefiniteLength);

impl JsValue for CheckboxInputWidth {
    fn ts_type(_types: &mut TsTypes) -> String {
        "number | `${number}%` | `${number}rem`".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let text = value.as_string();
        if let Some(root_units) = text
            .as_deref()
            .and_then(|text| text.trim().strip_suffix("rem"))
        {
            return root_units
                .trim_end()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite())
                .map(|value| Self(DefiniteLength::from(rems(value))))
                .ok_or_else(|| value.expected("a finite rem length"));
        }
        <DefiniteLength as JsValue>::from_js(value).map(Self)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// The kind of feedback associated with the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CheckboxInputStatusKind {
    /// The application considers the value invalid.
    Error,
    /// The application has a caution to share.
    Warning,
    /// The application has confirmed the value.
    Success,
}

/// Validation state and an optional message displayed under the choice.
#[derive(Debug, Clone, PartialEq, Eq, JsObject)]
pub struct CheckboxInputStatus {
    /// The feedback kind. An error marks the checkbox invalid.
    #[prop(rename = "type")]
    pub kind: CheckboxInputStatusKind,
    /// Supporting text to display and associate with the choice.
    pub message: Option<SharedString>,
}

/// An activation request shared by the change handlers.
#[derive(Debug, Default)]
#[class]
pub struct CheckboxInputChange {
    prevented: Rc<Cell<bool>>,
}

#[class]
impl CheckboxInputChange {
    /// Stops the action associated with this request.
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }

    /// Whether the action was cancelled by a handler.
    #[getter]
    pub fn default_prevented(&self) -> bool {
        self.prevented.get()
    }
}

type ChangeFuture = Pin<Box<dyn Future<Output = Result<(), String>>>>;
type ChangeHandler = dyn Fn(bool, Instance<CheckboxInputChange>) -> ChangeFuture;

/// A handler Rust or TSX can supply for a checkbox activation.
#[derive(Clone)]
pub struct CheckboxInputHandler(Rc<ChangeHandler>);

impl CheckboxInputHandler {
    /// Runs a handler immediately, allowing it to cancel the pending action.
    pub fn sync(handler: impl Fn(bool, &CheckboxInputChange) + 'static) -> Self {
        Self(Rc::new(move |checked, event| {
            event.with(|event| handler(checked, event));
            Box::pin(std::future::ready(Ok(())))
        }))
    }

    /// Runs an action to settlement. Return an error to end a failed action.
    pub fn asynchronous<F>(handler: impl Fn(bool) -> F + 'static) -> Self
    where
        F: Future<Output = Result<(), String>> + 'static,
    {
        Self(Rc::new(move |checked, _| Box::pin(handler(checked))))
    }
}

impl fmt::Debug for CheckboxInputHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CheckboxInputHandler")
    }
}

impl PartialEq for CheckboxInputHandler {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl JsValue for CheckboxInputHandler {
    fn ts_type(types: &mut TsTypes) -> String {
        let event = <Instance<CheckboxInputChange> as Arg>::ts_type(types);
        format!("((checked: boolean, event: {event}) => void | Promise<void>)")
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        type JsHandler = Callback<(bool, Instance<CheckboxInputChange>)>;
        let callback = <JsHandler as Arg>::from_js(value)?;
        Ok(Self(Rc::new(move |checked, event| {
            Box::pin(callback.call_async((checked, event)))
        })))
    }

    fn to_js<'a>(&self, _host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError("CheckboxInput handlers are input only".into()))
    }
}

/// Properties shared by Rust and TSX CheckboxInput instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxInputProps {
    /// The accessible name and default visible label.
    pub label: Prop<SharedString>,
    /// The caller's checked, unchecked, or mixed value.
    pub value: Prop<CheckboxInputValue>,
    /// Keep the accessible name and description while hiding the label block.
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    /// Decorative content before the visible label.
    pub label_icon: Prop<Option<Slot>>,
    /// Supporting text below the label.
    pub description: Prop<Option<SharedString>>,
    /// Extra screen-reader text, read before the field's visible description and status.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// Validation state and optional message.
    pub status: Prop<Option<CheckboxInputStatus>>,
    /// The control's size. Defaults to md.
    #[prop(default)]
    pub size: Prop<CheckboxInputSize>,
    /// Width of the whole field, in points, percentages, or rems.
    #[prop(rename = "width")]
    pub field_width: Prop<Option<CheckboxInputWidth>>,
    /// Decorative replacement for the selection indicator. Its size is used for layout.
    pub indicator: Prop<Option<Slot>>,
    /// Suppress activation and dim the indicator and label.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Explain why the option is disabled.
    pub disabled_message: Prop<Option<SharedString>>,
    /// Keep focus and normal colors while preventing changes.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Show a spinner and refuse activation while the caller is busy.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Display an optional marker beside the label.
    #[prop(default)]
    pub is_optional: Prop<bool>,
    /// Display a required marker beside the label.
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Request a boolean value before running the action.
    #[prop(rename = "onChange")]
    pub change_listener: Prop<Option<CheckboxInputHandler>>,
    /// Run after an uncancelled request and show its optimistic value until it settles.
    pub change_action: Prop<Option<CheckboxInputHandler>>,
}

/// Focus events emitted by the checkbox row.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxInputEvent {
    /// The checkbox received keyboard focus.
    Focus,
    /// The checkbox lost keyboard focus.
    Blur,
}

/// An Astryx Neutral checkbox with a caller-controlled selection and field feedback.
#[component]
pub fn CheckboxInput(props: CheckboxInputProps, cx: Scope<CheckboxInputEvent>) -> impl IntoElement {
    let owner = Owner::current();
    let task = stored(None::<Spawned<()>>);
    let handling_change = signal(false);
    let pending = signal(None);
    let shown = move || pending.get().unwrap_or_else(|| props.value.get());
    let busy = move || props.is_loading.get() || shown() != props.value.get();
    let marked = move || shown() != CheckboxInputValue::Unchecked;
    let disabled_message = move || {
        props
            .is_disabled
            .get()
            .then(|| props.disabled_message.get())
            .flatten()
            .filter(|reason| !reason.trim().is_empty())
    };
    let description = move || {
        let status = props.status.get().and_then(|status| status.message);
        let read_only = props
            .is_read_only
            .get()
            .then(|| local("Read only", "只读").into());
        let required = props
            .is_required
            .get()
            .then(|| local("Required", "必填").into());
        let combined = [
            props.accessibility_description.get(),
            props.description.get(),
            status,
            disabled_message(),
            read_only,
            required,
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.trim().is_empty())
        .map(|part| part.to_string())
        .collect::<Vec<_>>()
        .join("\n");
        (!combined.is_empty()).then(|| combined.into())
    };
    let invalid = move || {
        props
            .status
            .get()
            .is_some_and(|status| status.kind == CheckboxInputStatusKind::Error)
    };
    let editable = move || !props.is_disabled.get() && !props.is_read_only.get() && !busy();

    let was_busy = stored(false);
    effect(move || {
        let is_busy = busy();
        if was_busy.with(|previous| std::mem::replace(previous, is_busy)) != is_busy && is_busy {
            announce_for_accessibility(untracked(|| local("Loading", "正在加载")));
        }
    });

    let uses_default_indicator = move || props.indicator.get().is_none();
    let fill = move || {
        if !uses_default_indicator() {
            AdaptiveColor::TRANSPARENT
        } else if marked() {
            theme::accent()
        } else if props.is_disabled.get() {
            theme::checkbox_muted()
        } else {
            theme::surface()
        }
    };
    let border = move || {
        if !uses_default_indicator() {
            AdaptiveColor::TRANSPARENT
        } else if props.is_disabled.get() {
            theme::checkbox_disabled_border()
        } else if marked() {
            theme::accent()
        } else {
            theme::border()
        }
    };
    let mark_color = move || {
        if marked() {
            theme::on_accent()
        } else {
            theme::accent()
        }
    };

    let indicator = view()
        .relative()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .style_when(uses_default_indicator, |style| {
            style.size(move || props.size.get().side()).border_1()
        })
        .border_color(border)
        .bg(fill)
        .opacity(move || {
            if props.is_disabled.get() {
                0.5_f32
            } else {
                1.0
            }
        })
        .group_hover_named("checkbox-input", |s| {
            s.bg(move || {
                if editable() && uses_default_indicator() {
                    theme::checkbox_hover(fill(), if marked() { 0.15 } else { 0.05 })
                } else {
                    fill()
                }
            })
            .border_color(move || {
                if editable() && uses_default_indicator() {
                    theme::checkbox_hover(border(), if marked() { 0.15 } else { 0.20 })
                } else {
                    border()
                }
            })
        })
        .group_focus_visible_named("checkbox-input", |s| {
            s.outline(px(2.0))
                .outline_offset(px(3.0))
                .outline_color(theme::focus)
        })
        .child(
            when(uses_default_indicator, move || {
                when(busy, move || spinner(mark_color)).otherwise(move || {
                    when(
                        move || shown() == CheckboxInputValue::Indeterminate,
                        move || {
                            mark_svg("0 0 12 2", MIXED_MARK)
                                .w(move || props.size.get().side() / 2.0)
                                .h(px(2.0))
                                .text_color(theme::on_accent)
                        },
                    )
                    .otherwise(move || {
                        when(
                            move || shown() == CheckboxInputValue::Checked,
                            move || {
                                mark_svg("0 0 10 10", CHECK_MARK)
                                    .size(move || props.size.get().mark())
                                    .text_color(theme::on_accent)
                            },
                        )
                    })
                })
            })
            .otherwise(move || {
                view()
                    .relative()
                    .slot(props.indicator.get(), |slot| {
                        slot.opacity(move || if busy() { 0.0_f32 } else { 1.0 })
                    })
                    .child(when(busy, || {
                        view()
                            .absolute()
                            .inset_0()
                            .items_center()
                            .justify_center()
                            .child(spinner(theme::accent))
                    }))
            }),
        )
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(px(6.0))
                .bg(theme::pressed_overlay)
                .opacity(0.0)
                .transition_opacity()
                .duration(move || if reduce_motion() { 0.0_f32 } else { 125.0 })
                .group_active_named("checkbox-input", |s| {
                    s.opacity(move || if editable() { 1.0_f32 } else { 0.0 })
                        .duration(0.0)
                }),
        )
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None);

    let label = move || {
        view()
            .flex_col()
            .min_w(px(0.0))
            .flex_shrink(1.0)
            .accessibility_elements_hidden(true)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .min_h(px(20.0))
                    .gap(px(4.0))
                    .child(when(
                        move || props.label_icon.get().is_some(),
                        move || {
                            view().slot(props.label_icon.get(), |slot| {
                                slot.size(px(16.0))
                                    .pointer_events(PointerEvents::None)
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                            })
                        },
                    ))
                    .child(
                        text(props.label)
                            .min_w(px(0.0))
                            .text_size(px(14.0))
                            .line_height(LineHeight::Points(px(20.0)))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || {
                                if props.is_disabled.get() {
                                    theme::checkbox_disabled_text()
                                } else {
                                    theme::foreground()
                                }
                            }),
                    )
                    .child(when(
                        move || props.is_optional.get() || props.is_required.get(),
                        move || {
                            supporting_text(text(move || {
                                if props.is_optional.get() {
                                    local("∙ Optional", "∙ 选填")
                                } else {
                                    local("∙ Required", "∙ 必填")
                                }
                            }))
                        },
                    )),
            )
            .child(when(
                move || props.description.get().is_some(),
                move || supporting_text(text(move || props.description.get().unwrap_or_default())),
            ))
    };
    let row = view()
        .group_named("checkbox-input")
        .role(AccessibilityRole::Checkbox)
        .label(props.label)
        .optional_accessibility_description(description)
        .accessibility_state(move || AccessibilityState {
            checked: Some(match shown() {
                CheckboxInputValue::Unchecked => Checked::False,
                CheckboxInputValue::Checked => Checked::True,
                CheckboxInputValue::Indeterminate => Checked::Mixed,
            }),
            busy: busy(),
            invalid: invalid(),
            ..AccessibilityState::default()
        })
        .disabled(props.is_disabled)
        .focusable(true)
        .on_focus(move || cx.emit(CheckboxInputEvent::Focus))
        .on_blur(move || cx.emit(CheckboxInputEvent::Blur))
        .capture_keys(KeyCapture::keys([
            Keystroke::parse("enter", os()).expect("Enter is a valid NSH shortcut")
        ]))
        .flex_row()
        .items_center()
        .gap(move || {
            px(if props.is_label_hidden.get() {
                0.0
            } else {
                8.0
            })
        })
        .style_when(editable, |s| s.cursor_pointer())
        .on_press(move || {
            if !editable() || handling_change.get_untracked() {
                return;
            }
            let on_change = props.change_listener.get_untracked();
            let action = props.change_action.get_untracked();
            if on_change.is_none() && action.is_none() {
                return;
            }

            let next = shown() != CheckboxInputValue::Checked;
            let prevented = Rc::new(Cell::new(false));
            let event = Instance::new(CheckboxInputChange {
                prevented: prevented.clone(),
            });
            handling_change.set(true);
            let request = owner.run(|| {
                spawn(async move {
                    let result = async {
                        if let Some(handler) = on_change {
                            (handler.0)(next, event.clone()).await?;
                        }
                        if let Some(action) = action
                            && !prevented.get()
                        {
                            pending.set(Some(next.into()));
                            (action.0)(next, event).await?;
                        }
                        Ok::<(), String>(())
                    }
                    .await;
                    batch(|| {
                        pending.set(None);
                        handling_change.set(false);
                    });
                    if let Err(error) = result {
                        eprintln!("CheckboxInput change failed: {error}");
                    }
                })
            });
            task.with(|previous| *previous = Some(request));
        })
        .child(indicator)
        .child(when(move || !props.is_label_hidden.get(), label));

    view()
        .self_start()
        .min_w(px(0.0))
        .max_w(relative(1.0))
        .w(move || {
            props
                .field_width
                .get()
                .map_or(Length::Auto, |width| width.0.into())
        })
        .tooltip(
            tooltip()
                .open(move || disabled_message().is_none().then_some(false))
                .rounded(px(8.0))
                .bg(theme::foreground)
                .text_color(theme::surface)
                .text_size(px(12.0))
                .px(px(8.0))
                .py(px(4.0))
                .child(text(move || disabled_message().unwrap_or_default())),
        )
        .child(row)
        .child(when(
            move || {
                props
                    .status
                    .get()
                    .and_then(|status| status.message)
                    .is_some_and(|message| !message.is_empty())
            },
            move || {
                let kind = move || {
                    props
                        .status
                        .get()
                        .map_or(CheckboxInputStatusKind::Error, |status| status.kind)
                };
                view()
                    .mt(px(4.0))
                    .min_h(px(36.0))
                    .p(px(8.0))
                    .rounded(px(10.0))
                    .flex_row()
                    .gap(px(4.0))
                    .bg(move || kind().colors().0)
                    .text_color(move || kind().colors().1)
                    .text_size(px(12.0))
                    .line_height(LineHeight::Points(px(20.0)))
                    .child(
                        text(move || kind().symbol())
                            .flex_shrink_0()
                            .accessibility_elements_hidden(true),
                    )
                    .child(
                        text(move || {
                            props
                                .status
                                .get()
                                .and_then(|status| status.message)
                                .unwrap_or_default()
                        })
                        .min_w(px(0.0)),
                    )
            },
        ))
}

impl CheckboxInputElement {
    /// Sets the whole field's width in points, percentages, or rems.
    pub fn width<M>(self, width: impl IntoProp<Option<DefiniteLength>, M>) -> Self {
        match width.into_prop() {
            Reactive::Static(width) => self.field_width(width.map(CheckboxInputWidth)),
            Reactive::Bound(width) => self.field_width(move || width().map(CheckboxInputWidth)),
        }
    }

    /// Runs a Rust listener before the action, with an opportunity to prevent it.
    pub fn on_change(self, handler: impl Fn(bool, &CheckboxInputChange) + 'static) -> Self {
        self.change_listener(CheckboxInputHandler::sync(handler))
    }
}

impl CheckboxInputStatusKind {
    fn colors(self) -> (AdaptiveColor, AdaptiveColor) {
        match self {
            Self::Error => (theme::danger_muted(), theme::on_danger_muted()),
            Self::Warning => (
                theme::checkbox_warning_muted(),
                theme::checkbox_on_warning_muted(),
            ),
            Self::Success => (
                theme::checkbox_success_muted(),
                theme::checkbox_on_success_muted(),
            ),
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Error => "⊗",
            Self::Warning => "⚠",
            Self::Success => "✓",
        }
    }
}

fn mark_svg(view_box: &str, markup: &str) -> Svg {
    let forced_colors = if os() == Os::Web {
        "<style>@media (forced-colors: active) { path { stroke: CanvasText; } rect { fill: CanvasText; } }</style>"
    } else {
        ""
    };
    svg(ImageSrc::svg_markup(&format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='{view_box}' preserveAspectRatio='none'>{forced_colors}{markup}</svg>"
    )))
}

fn supporting_text(label: Text) -> Text {
    label
        .min_h(px(20.0))
        .text_size(px(12.0))
        .line_height(LineHeight::Points(px(20.0)))
        .text_color(theme::checkbox_supporting_text)
}

fn local(english: &'static str, chinese: &'static str) -> &'static str {
    if locale().language() == "zh" {
        chinese
    } else {
        english
    }
}

fn spinner(color: impl Fn() -> AdaptiveColor + Copy + 'static) -> impl IntoElement {
    let angle = animated_value(0.0);
    effect(move || {
        if !reduce_motion() {
            let rotation =
                Animation::timing(&angle, 360.0, Timing::new(800.0, Easing::Linear)).looped(None);
            rotation.start();
            cleanup(move || rotation.stop());
        }
    });
    view()
        .size(px(14.0))
        .rounded_full()
        .border(px(2.0))
        .border_color(move || color().opacity(0.25))
        .border_t_color(color)
        .bind_rotate(&angle)
}
