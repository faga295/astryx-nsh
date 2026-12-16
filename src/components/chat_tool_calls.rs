use super::content_renderer::ContentRenderer;
use super::node_content::{NodeContent, RetainedJsValue, retain_js_value};
use std::{cell::Cell, fmt};

use crate::{BadgeVariant, IconSize, icon, theme};
use nsh_core::{
    JsonValue, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// Opaque application data. JavaScript values retain identity, including
/// functions, class instances and cyclic objects, when returned to renderers.
#[derive(Clone)]
pub enum ChatToolCallData {
    Undefined,
    Json(JsonValue),
    #[doc(hidden)]
    Script(RetainedJsValue),
}
impl fmt::Debug for ChatToolCallData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undefined => f.write_str("undefined"),
            Self::Json(value) => value.fmt(f),
            Self::Script(_) => f.write_str("ChatToolCallData(<JS value>)"),
        }
    }
}
impl PartialEq for ChatToolCallData {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Undefined, Self::Undefined) => true,
            (Self::Json(a), Self::Json(b)) => a == b,
            (Self::Script(a), Self::Script(b)) => a == b,
            _ => false,
        }
    }
}
impl Default for ChatToolCallData {
    fn default() -> Self {
        Self::Undefined
    }
}
impl From<JsonValue> for ChatToolCallData {
    fn from(value: JsonValue) -> Self {
        Self::Json(value)
    }
}
impl JsValue for ChatToolCallData {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == nsh_core::element::JsKind::Undefined {
            return Ok(Self::Undefined);
        }
        if value.host().retain(value.raw()).is_some() {
            retain_js_value(value).map(Self::Script)
        } else {
            JsonValue::from_js(value).map(Self::Json)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Undefined => Ok(JsOwned::new(host, host.undefined())),
            Self::Json(value) => value.to_js(host),
            Self::Script(handle) => handle.to_js(host),
        }
    }
}

/// The execution state supplied by the application.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatToolCallStatus {
    Pending,
    Running,
    #[default]
    Complete,
    Error,
}

/// Content supplied in a tool call's stats or result detail.
pub type ChatToolCallContent = NodeContent;

/// A tool invocation in an assistant message.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct ChatToolCallItem {
    pub name: SharedString,
    pub status: ChatToolCallStatus,
    pub target: Option<SharedString>,
    pub node: Option<SharedString>,
    /// Shown after the call completes.
    pub duration: Option<SharedString>,
    pub additions: Option<f64>,
    pub deletions: Option<f64>,
    pub stats: Option<ChatToolCallContent>,
    pub error_message: Option<SharedString>,
    /// Detail text, or a fallback for the application's detail renderer.
    pub result_detail: Option<ChatToolCallContent>,
    /// Use a stable, unique key when calls can be inserted or reordered.
    pub key: Option<SharedString>,
    /// Application data made available unchanged to custom renderers.
    pub data: ChatToolCallData,
}

impl JsValue for ChatToolCallItem {
    fn ts_type(types: &mut TsTypes) -> String {
        let status = ChatToolCallStatus::ts_type(types);
        types.declare("ChatToolCallItem",move |_|format!("export interface ChatToolCallItem {{ name:string; status?:{status}; target?:string; node?:string; duration?:string; additions?:number; deletions?:number; stats?:JSX.Element; errorMessage?:string; resultDetail?:JSX.Element; key?:string; data?:unknown; }}"))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        macro_rules! field {
            ($name:literal,$ty:ty) => {
                <$ty>::from_js(value.field($name)?.get())?
            };
        }
        let status = value.field("status")?;
        Ok(Self {
            name: field!("name", SharedString),
            status: if status.get().is_nullish() {
                ChatToolCallStatus::default()
            } else {
                ChatToolCallStatus::from_js(status.get())?
            },
            target: field!("target", Option<SharedString>),
            node: field!("node", Option<SharedString>),
            duration: field!("duration", Option<SharedString>),
            additions: field!("additions", Option<f64>),
            deletions: field!("deletions", Option<f64>),
            stats: field!("stats", Option<NodeContent>),
            error_message: field!("errorMessage", Option<SharedString>),
            result_detail: field!("resultDetail", Option<NodeContent>),
            key: field!("key", Option<SharedString>),
            data: field!("data", ChatToolCallData),
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (name, value) in [
            ("name", self.name.to_js(host)?),
            ("status", self.status.to_js(host)?),
            ("target", self.target.to_js(host)?),
            ("node", self.node.to_js(host)?),
            ("duration", self.duration.to_js(host)?),
            ("additions", self.additions.to_js(host)?),
            ("deletions", self.deletions.to_js(host)?),
            ("stats", self.stats.to_js(host)?),
            ("errorMessage", self.error_message.to_js(host)?),
            ("resultDetail", self.result_detail.to_js(host)?),
            ("key", self.key.to_js(host)?),
            ("data", self.data.to_js(host)?),
        ] {
            host.set_field(object.get().raw(), name, value.into_raw())?;
        }
        Ok(object)
    }
}

impl ChatToolCallItem {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatToolCallsProps {
    /// Tool calls in the order they happened.
    pub calls: Prop<Vec<ChatToolCallItem>>,
    /// Label shown when the group is expanded.
    pub label: Prop<Option<SharedString>>,
    /// The group state when owned by the application.
    pub is_expanded: Prop<Option<bool>>,
    /// The initial uncontrolled state. Defaults to collapsed.
    #[prop(default)]
    pub default_is_expanded: Prop<bool>,
    /// Allows an explicit language override for English or Simplified Chinese.
    /// Defaults to the surface locale.
    pub language: Prop<Option<SharedString>>,
    /// Renders extra statistics next to a call.
    pub render_stats: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    /// Replaces the text in calls that supply a result detail.
    pub render_result_detail: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChatToolCallsEvent {
    /// The expansion state requested by the user.
    #[args(event)]
    ExpandedChange(bool),
}

/// Displays the tool activity in an assistant message.
#[component]
pub fn ChatToolCalls(props: ChatToolCallsProps, cx: Scope<ChatToolCallsEvent>) -> impl IntoElement {
    let internal = signal(props.default_is_expanded.get_untracked());
    let expanded = computed(move || props.is_expanded.get().unwrap_or_else(|| internal.get()));
    let explicit_language = computed(move || {
        props.language.with(|value| {
            value
                .as_ref()
                .map(|tag| tag.split(['-', '_']).next() == Some("zh"))
        })
    });
    let count = computed(move || props.calls.with(Vec::len));

    when(
        move || count.get() > 0,
        move || {
            let panel = element_ref();
            let next_render_id = Cell::new(0_u64);
            let show_rows = computed(move || count.get() == 1 || expanded.get());
            let rows = each(
                move || {
                    let calls = props.calls.get();
                    let single = calls.len() == 1;
                    calls
                        .into_iter()
                        .map(|call| (single, call))
                        .collect::<Vec<_>>()
                },
                |(single, call)| {
                    if *single && call.key.is_none() {
                        SharedString::from("single")
                    } else {
                        row_key(call)
                    }
                },
                move |item, _| {
                    let open = signal(false);
                    let render_id = next_render_id.get();
                    next_render_id.set(render_id + 1);
                    let render_key = SharedString::from(render_id.to_string());
                    let call = computed(move || item.with(|(_, call)| call.clone()));
                    call_row(
                        call,
                        open,
                        explicit_language,
                        show_rows,
                        show_rows,
                        render_key,
                        props.render_stats,
                        props.render_result_detail,
                        cx.__host(),
                    )
                },
            );
            let group_title = computed(move || {
                let count_label = group_count(count.get(), explicit_language.get());
                if expanded.get() {
                    return props.label.get().unwrap_or(count_label);
                }
                props.calls.with(|calls| {
                    calls.last().map_or(count_label.clone(), |call| {
                        format!("{count_label} · {}", call_title(call)).into()
                    })
                })
            });
            let accessible_title = move || {
                if expanded.get() {
                    return group_title.get();
                }
                props.calls.with(|calls| {
                    calls.last().map_or_else(
                        || group_title.get(),
                        |call| {
                            format!(
                                "{} · {}",
                                group_title.get(),
                                call_status(call, explicit_language.get())
                            )
                            .into()
                        },
                    )
                })
            };
            let latest_status = computed(move || {
                props.calls.with(|calls| {
                    calls
                        .last()
                        .map_or(ChatToolCallStatus::Complete, |call| call.status)
                })
            });
            let latest_error = computed(move || {
                props.calls.with(|calls| {
                    calls.last().and_then(|call| error_text(call).cloned())
                })
            });
            let header = when(move || count.get() > 1, move || {
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(accessible_title)
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(expanded.get()),
                        ..AccessibilityState::default()
                    })
                    .accessibility_controls(Some(panel))
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .min_h(px(24.))
                    .py(px(2.))
                    .select_none()
                    .cursor_pointer()
                    .rounded(theme::radius_inner())
                    .hover(|s| s.bg(theme::button_hover(AdaptiveColor::TRANSPARENT)))
                    .focus_visible(|s| {
                        super::interaction::focus_ring_style(
                            s,
                            super::interaction::FocusRingTone::Accent,
                        )
                    })
                    .on_press(move |_: &PressEvent| {
                        let next = !expanded.get_untracked();
                        if props.is_expanded.get_untracked().is_none() {
                            internal.set(next);
                        }
                        cx.emit(ChatToolCallsEvent::ExpandedChange(next));
                    })
                    .child(dynamic(move || {
                        if expanded.get() {
                            view()
                                .size(px(16.))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .text_color(secondary())
                                .child(
                                    icon("wrench")
                                        .size(IconSize::Sm)
                                        .color(crate::IconColor::Inherit),
                                )
                                .into_element()
                        } else {
                            props.calls.with(|calls| {
                                let Some(call) = calls.last() else {
                                    return view().into_element();
                                };
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.))
                                    .min_w(px(0.))
                                    .child(status_icon(
                                        latest_status,
                                        latest_error,
                                        explicit_language.get(),
                                        true,
                                    ))
                                    .child(call_name(call.name.clone()))
                                    .child(dynamic({
                                        let target = call.target.clone();
                                        move || {
                                            target.clone().map(|target| {
                                                text(target)
                                                    .text_size(px(12.))
                                                    .line_height(LineHeight::Points(px(20.)))
                                                    .text_color(secondary())
                                                    .truncate()
                                                    .min_w(px(0.))
                                                    .flex_shrink(10.0_f32)
                                                    .into_element()
                                            })
                                        }
                                    }))
                                    .into_element()
                            })
                        }
                    }))
                    .child(dynamic(move || {
                        if expanded.get() {
                            text(group_title.get())
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(secondary())
                                .truncate()
                                .into_element()
                        } else {
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(2.))
                                .flex_shrink_0()
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(secondary())
                                .child(
                                    icon("wrench")
                                        .size(IconSize::Xsm)
                                        .color(crate::IconColor::Inherit),
                                )
                                .child(text(count.get().to_string()))
                                .into_element()
                        }
                    }))
                    .child(
                        view()
                            .size(px(14.))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .text_color(secondary())
                            .style_with(move |s| theme::chevron_rotation(s, expanded.get()))
                            .child(
                                icon("chevronDown")
                                    .size(IconSize::Xsm)
                                    .color(crate::IconColor::Inherit),
                            ),
                    )
                    .into_element()
            });
            view()
                .app_class("w-fit")
                .max_w(relative(1.))
                .min_w(px(0.))
                .flex_col()
                .mt(px(8.))
                .gap(px(2.))
                .child(header)
                .child(
                    view()
                        .grid()
                        .grid_template_rows(move || {
                            if show_rows.get() {
                                SharedString::new_static("1fr")
                            } else {
                                SharedString::new_static("0fr")
                            }
                        })
                        .style_with(move |s| {
                            let s = s.transition_none();
                            if reduce_motion() {
                                s
                            } else {
                                let [x1, y1, x2, y2] = theme::EASE_STANDARD;
                                s.transition_all()
                                    .duration(theme::DURATION_MEDIUM)
                                    .ease_bezier(x1, y1, x2, y2)
                            }
                        })
                        .element_ref(&panel)
                        .accessibility_elements_hidden(move || !show_rows.get())
                        .pointer_events(move || {
                            if show_rows.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .child(
                            view()
                                .min_h(px(0.))
                                .overflow_hidden()
                                .px(px(4.))
                                .mx(px(-4.))
                                .flex_col()
                                .child(rows),
                        ),
                )
                .into_element()
        },
    )
}

fn row_key(call: &ChatToolCallItem) -> SharedString {
    match &call.key {
        Some(key) => format!("key:{key}").into(),
        None => format!(
            "metadata:{:?}",
            (
                &call.name,
                call.status,
                &call.target,
                &call.node,
                &call.duration,
                call.additions,
                call.deletions,
                &call.error_message,
            ),
        )
        .into(),
    }
}

fn mono_font() -> SharedString {
    nsh_core::element::tokens()
        .font("font-mono")
        .map(|font| SharedString::from(font.to_string()))
        .unwrap_or_else(|| SharedString::new_static("monospace"))
}

fn call_name(name: SharedString) -> Text {
    text(name)
        .text_size(px(12.))
        .line_height(LineHeight::Points(px(20.)))
        .font_family(mono_font())
        .font_weight(FontWeight::MEDIUM)
        .text_color(secondary())
        .truncate()
        .flex_shrink(1.0_f32)
        .min_w(px(32.))
}

fn summary_row(
    call: Memo<ChatToolCallItem>,
    open: Signal<bool>,
    language: Memo<Option<bool>>,
    stats: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    host: nsh_core::NodeId,
    render_key: SharedString,
) -> View {
    let has_detail = computed(move || call.with(|call| call.result_detail.is_some()));
    let status = computed(move || call.with(|call| call.status));
    let error = computed(move || call.with(|call| error_text(call).cloned()));
    let stats_key = render_key.clone();
    view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .min_h(px(24.))
        .py(px(2.))
        .min_w(px(0.))
        .child(status_icon(status, error, language.get(), false))
        .child(dynamic(move || {
            call_name(call.with(|call| call.name.clone()))
        }))
        .child(dynamic(move || {
            call.with(|call| call.node.clone()).map(|node| {
                crate::badge()
                    .variant(BadgeVariant::Neutral)
                    .label(NodeContent::from(node))
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            call.with(|call| call.target.clone()).map(|target| {
                text(target)
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(secondary())
                    .truncate()
                    .min_w(px(0.))
                    .flex_shrink(10.0_f32)
                    .into_element()
            })
        }))
        .child(when(
            move || {
                call.with(|call| {
                    call.additions.is_some() || call.deletions.is_some() || call.stats.is_some()
                }) || stats.get().is_some()
            },
            move || {
                let key = stats_key.clone();
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(4.))
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(secondary())
                    .child(dynamic(move || {
                        call.with(|call| call.additions).map(|value| {
                            text(format!("+{value}"))
                                .text_color(added_color())
                                .into_element()
                        })
                    }))
                    .child(dynamic(move || {
                        call.with(|call| call.deletions).map(|value| {
                            text(format!("-{value}"))
                                .text_color(theme::danger())
                                .into_element()
                        })
                    }))
                    .child(dynamic(move || {
                        if let Some(render) = stats.get() {
                            return render
                                .render(host, key.to_string(), call.get())
                                .into_element();
                        }
                        call.get()
                            .stats
                            .map(|content| content.render(host, format!("stats:{key}")))
                            .unwrap_or_else(|| dynamic(|| ()).into_element())
                    }))
            },
        ))
        .child(when(
            move || call.with(|call| call.duration.is_some() && call.status == ChatToolCallStatus::Complete),
            move || {
                text(move || call.with(|call| call.duration.clone().unwrap_or_default()))
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(secondary())
                    .flex_shrink_0()
            },
        ))
        .child(when(has_detail, move || {
            view()
                .size(px(14.))
                .flex_shrink_0()
                .ms(Length::Auto)
                .items_center()
                .justify_center()
                .text_color(secondary())
                .style_with(move |s| theme::chevron_rotation(s, open.get()))
                .child(
                    icon("chevronDown")
                        .size(IconSize::Xsm)
                        .color(crate::IconColor::Inherit),
                )
        }))
}

fn call_row(
    call: Memo<ChatToolCallItem>,
    open: Signal<bool>,
    language: Memo<Option<bool>>,
    group_expanded: Memo<bool>,
    group_visible: Memo<bool>,
    render_key: SharedString,
    stats: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    detail: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    host: nsh_core::NodeId,
) -> impl IntoElement {
    let has_detail = computed(move || call.with(|call| call.result_detail.is_some()));
    let accessible_name = move || -> SharedString {
        call.with(|call| {
            let mut parts = vec![call_title(call), call_status(call, language.get())];
            parts.extend(call.additions.map(|count| format!("+{count}").into()));
            parts.extend(call.deletions.map(|count| format!("-{count}").into()));
            let metadata = metadata(call, true);
            if !metadata.is_empty() {
                parts.push(metadata);
            }
            parts.join(" · ").into()
        })
    };
    let panel = element_ref();
    let row_detail_key = render_key.clone();
    let detail_key = render_key.clone();
    let plain_key = render_key;
    let row = when(
        has_detail,
        move || {
            let detail_summary = summary_row(call, open, language, stats, host, row_detail_key.clone());
            view()
                .role(AccessibilityRole::Button)
                .focusable(move || group_expanded.get())
                .label(accessible_name)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    ..AccessibilityState::default()
                })
                .accessibility_controls(move || open.get().then_some(panel))
                .flex_row()
                .items_center()
                .min_h(px(24.))
                .py(px(2.))
                .px(px(4.))
                .mx(px(-4.))
                .rounded(theme::radius_element())
                .cursor_pointer()
                .hover(|s| s.bg(theme::button_hover(AdaptiveColor::TRANSPARENT)))
                .focus_visible(|s| {
                    super::interaction::focus_ring_style(
                        s,
                        super::interaction::FocusRingTone::Accent,
                    )
                })
                .on_press(move |_: &PressEvent| {
                    if group_expanded.get_untracked() {
                        open.update(|open| *open = !*open);
                    }
                })
                .child(detail_summary)
        },
    )
    .otherwise(move || {
        let plain_summary = summary_row(call, open, language, stats, host, plain_key.clone());
        view()
            .flex_row()
            .items_center()
            .min_h(px(24.))
            .py(px(2.))
            .px(px(4.))
            .mx(px(-4.))
            .rounded(theme::radius_element())
            .child(plain_summary)
    });
    let _ = group_visible;
    view()
        .min_w(px(0.))
        .gap(px(2.))
        .child(row)
        .child(
            view()
                .min_w(px(0.))
                .element_ref(&panel)
                .accessibility_elements_hidden(move || !has_detail.get() || !open.get())
                .child(when(
                    move || has_detail.get() && open.get(),
                    move || {
                        let key = detail_key.clone();
                        let renderer = detail.get();
                        let call_value = call.get();
                        view()
                            .min_w(px(0.))
                            .ps(px(22.))
                            .pb(px(8.))
                            .child(match renderer {
                                Some(render) => render
                                    .render(host, key.to_string(), call_value)
                                    .into_element(),
                                None => view()
                                    .min_w(px(0.))
                                    .child(call_value.result_detail.map(|content| {
                                        content.render(host, format!("detail:{key}"))
                                    }))
                                    .into_element(),
                            })
                    },
                )),
        )
}

fn status_icon(
    status: Memo<ChatToolCallStatus>,
    error: Memo<Option<SharedString>>,
    language: Option<bool>,
    compact: bool,
) -> impl IntoElement {
    let color = move || match status.get() {
        ChatToolCallStatus::Pending => theme::text_disabled(),
        ChatToolCallStatus::Running => theme::accent(),
        ChatToolCallStatus::Complete => added_color(),
        ChatToolCallStatus::Error => theme::danger(),
    };
    let announcement = move || {
        call_status_from_status(status.get(), language, error.get().as_deref())
    };
    view()
        .relative()
        .size(px(16.))
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(color)
        .tooltip(
            nsh_base::tooltip()
                .disabled(move || !compact && error.get().is_none())
                .child(text(move || error.get().unwrap_or_default())),
        )
        .child(dynamic(move || match status.get() {
            ChatToolCallStatus::Running | ChatToolCallStatus::Pending => {
                super::spinner::spinner()
                    .size(super::spinner::SpinnerSize::Sm)
                    .shade(super::spinner::SpinnerShade::Subtle)
                    .accessibility_elements_hidden(true)
                    .into_element()
            }
            ChatToolCallStatus::Complete => icon("success")
                .size(IconSize::Xsm)
                .color(crate::IconColor::Inherit)
                .into_element(),
            ChatToolCallStatus::Error => icon("error")
                .size(IconSize::Xsm)
                .color(crate::IconColor::Inherit)
                .into_element(),
        }))
        .child(crate::visually_hidden(move || announcement()))
}

fn call_title(call: &ChatToolCallItem) -> SharedString {
    match &call.target {
        Some(target) => format!("{} · {target}", call.name).into(),
        None => call.name.clone(),
    }
}

fn group_count(count: usize, chinese: Option<bool>) -> SharedString {
    match chinese {
        Some(true) => format!("{count} 次工具调用").into(),
        Some(false) => format!("{count} tool calls").into(),
        None => super::i18n::translate_key_with(
            "@astryx.chatToolCalls.groupLabel",
            "{count} tool calls",
            "{count} 次工具调用",
            &[("count", &count.to_string())],
        ),
    }
}

fn error_text(call: &ChatToolCallItem) -> Option<&SharedString> {
    call.error_message
        .as_ref()
        .filter(|_| call.status == ChatToolCallStatus::Error)
}

fn call_status(call: &ChatToolCallItem, chinese: Option<bool>) -> SharedString {
    let status = status_label(call.status, chinese);
    match error_text(call) {
        Some(error) => format!("{status} · {error}").into(),
        None => status.into(),
    }
}

fn call_status_from_status(
    status: ChatToolCallStatus,
    chinese: Option<bool>,
    error: Option<&str>,
) -> SharedString {
    if status == ChatToolCallStatus::Error
        && let Some(error) = error
    {
        return match chinese {
            Some(true) => format!("失败：{error}").into(),
            Some(false) => format!("Failed: {error}").into(),
            None => super::i18n::translate_key_with(
                "@astryx.chatToolCalls.error",
                "Failed: {message}",
                "失败：{message}",
                &[("message", error)],
            ),
        };
    }
    status_label(status, chinese).into()
}

fn status_label(status: ChatToolCallStatus, chinese: Option<bool>) -> SharedString {
    use ChatToolCallStatus::{Complete, Error, Pending, Running};
    let (key, en, zh) = match status {
        Pending => ("@astryx.chatToolCalls.status.pending", "Pending", "等待中"),
        Running => ("@astryx.chatToolCalls.status.running", "Running", "运行中"),
        Complete => ("@astryx.chatToolCalls.status.complete", "Complete", "已完成"),
        Error => ("@astryx.chatToolCalls.status.error", "Failed", "失败"),
    };
    match chinese {
        Some(true) => zh.into(),
        Some(false) => en.into(),
        None => super::i18n::translate_key(key, en, zh),
    }
}

fn metadata(call: &ChatToolCallItem, include_stats: bool) -> SharedString {
    let duration = call
        .duration
        .as_deref()
        .filter(|_| call.status == ChatToolCallStatus::Complete);
    let stats = call
        .stats
        .as_ref()
        .map(ChatToolCallContent::plain_text)
        .filter(|value| include_stats && !value.is_empty());
    [call.node.as_deref(), duration, stats.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
        .into()
}

fn secondary() -> AdaptiveColor {
    theme::secondary_foreground()
}

fn added_color() -> AdaptiveColor {
    theme::adaptive(
        "astryx-icon-success",
        AdaptiveColor::rgb(0x2f7d33, 0x90ca90),
    )
}
