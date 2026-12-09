use super::content_renderer::ContentRenderer;
use super::node_content::{NodeContent, RetainedJsValue, retain_js_value};
use std::{cell::Cell, fmt};

use crate::theme;
use nsh_core::{
    JsonValue,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, View, locale},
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
    let chinese = computed(move || {
        props.language.with(|value| match value {
            Some(tag) => tag.split(['-', '_']).next() == Some("zh"),
            None => locale().language() == "zh",
        })
    });
    let count = computed(move || props.calls.with(Vec::len));

    when(
        move || count.get() > 0,
        move || {
            let panel = element_ref();
            let next_render_id = Cell::new(0_u64);
            let show_rows = computed(move || count.get() == 1 || expanded.get());
            view()
                .min_w(px(0.))
                .w_full()
                .gap(px(4.))
                .child(when(
                    move || count.get() > 1,
                    move || {
                        let title = computed(move || {
                            let count_label = group_count(count.get(), chinese.get());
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
                                return title.get();
                            }
                            props.calls.with(|calls| {
                                calls.last().map_or_else(
                                    || title.get(),
                                    |call| {
                                        format!(
                                            "{} · {}",
                                            title.get(),
                                            call_status(call, chinese.get())
                                        )
                                        .into()
                                    },
                                )
                            })
                        };
                        disclosure(expanded)
                            .label(accessible_title)
                            .accessibility_controls(Some(panel))
                            .on_press(move || {
                                let next = !expanded.get_untracked();
                                if props.is_expanded.get_untracked().is_none() {
                                    internal.set(next);
                                }
                                cx.emit(ChatToolCallsEvent::ExpandedChange(next));
                            })
                            .child(summary_text(title))
                            .child(when(
                                move || !expanded.get(),
                                move || {
                                    status_text(
                                        computed(move || {
                                            props.calls.with(|calls| {
                                                calls
                                                    .last()
                                                    .map_or(ChatToolCallStatus::Complete, |call| {
                                                        call.status
                                                    })
                                            })
                                        }),
                                        chinese,
                                        || None,
                                    )
                                },
                            ))
                            .child(chevron(expanded))
                    },
                ))
                .child(
                    view()
                        .min_w(px(0.))
                        .gap(px(4.))
                        .element_ref(&panel)
                        .accessibility_elements_hidden(move || !show_rows.get())
                        .child(each(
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
                                when(show_rows, move || {
                                    call_row(
                                        call,
                                        open,
                                        chinese,
                                        render_key.clone(),
                                        props.render_stats,
                                        props.render_result_detail,
                                        cx.__host(),
                                    )
                                })
                            },
                        )),
                )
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

fn call_row(
    call: Memo<ChatToolCallItem>,
    open: Signal<bool>,
    chinese: Memo<bool>,
    render_key: SharedString,
    stats: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    detail: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    host: nsh_core::NodeId,
) -> impl IntoElement {
    let has_detail = computed(move || call.with(|call| call.result_detail.is_some()));
    let accessible_name = move || -> SharedString {
        call.with(|call| {
            let mut parts = vec![call_title(call), call_status(call, chinese.get())];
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
    let stats_key = render_key.clone();
    let detail_key = render_key;

    let static_stats_key = stats_key.clone();
    view()
        .min_w(px(0.))
        .gap(px(4.))
        .child(
            when(has_detail, move || {
                disclosure(computed(move || open.get()))
                    .label(accessible_name)
                    .accessibility_controls(move || open.get().then_some(panel))
                    .on_press(move || open.update(|open| *open = !*open))
                    .child(call_summary(call, chinese, stats_key.clone(), stats, host))
                    .child(chevron(computed(move || open.get())))
            })
            .otherwise(move || {
                row_layout().child(call_summary(
                    call,
                    chinese,
                    static_stats_key.clone(),
                    stats,
                    host,
                ))
            }),
        )
        .child(when(
            move || call.with(|call| error_text(call).is_some()),
            move || {
                text(move || call.with(|call| error_text(call).cloned().unwrap_or_default()))
                    .text_color(theme::danger)
                    .text_size(px(12.))
                    .truncate()
                    .px(px(8.))
            },
        ))
        .child(
            view()
                .min_w(px(0.))
                .element_ref(&panel)
                .accessibility_elements_hidden(move || !has_detail.get() || !open.get())
                .child(when(
                    move || has_detail.get() && open.get(),
                    move || {
                        let key = detail_key.clone();
                        view()
                            .min_w(px(0.))
                            .rounded(px(6.))
                            .bg(theme::neutral)
                            .p(px(8.))
                            .child(dynamic(move || match detail.get() {
                                Some(render) => render
                                    .render(host, key.to_string(), call.get())
                                    .into_element(),
                                None => view()
                                    .text_color(theme::foreground)
                                    .text_size(px(13.))
                                    .children(call.get().result_detail.map(|content| {
                                        content.render(host, format!("detail:{key}"))
                                    }))
                                    .into_element(),
                            }))
                    },
                )),
        )
}

fn call_summary(
    call: Memo<ChatToolCallItem>,
    chinese: Memo<bool>,
    stats_key: SharedString,
    stats: Prop<Option<ContentRenderer<ChatToolCallItem>>>,
    host: nsh_core::NodeId,
) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.))
        .gap(px(2.))
        .child(summary_text(computed(move || call.with(call_title))))
        .child(
            view()
                .min_w(px(0.))
                .flex_row()
                .gap(px(6.))
                .child(status_text(
                    computed(move || call.with(|call| call.status)),
                    chinese,
                    move || call.with(|call| error_text(call).cloned()),
                ))
                .child(when(
                    move || call.with(|call| call.additions.is_some()),
                    move || {
                        text(move || {
                            call.with(|call| format!("+{}", call.additions.unwrap_or_default()))
                        })
                        .text_color(added_color)
                        .text_size(px(12.))
                        .truncate()
                    },
                ))
                .child(when(
                    move || call.with(|call| call.deletions.is_some()),
                    move || {
                        text(move || {
                            call.with(|call| format!("-{}", call.deletions.unwrap_or_default()))
                        })
                        .text_color(theme::danger)
                        .text_size(px(12.))
                        .truncate()
                    },
                ))
                .child(
                    text(move || call.with(|call| metadata(call, false)))
                        .text_size(px(12.))
                        .text_color(secondary)
                        .min_w(px(0.))
                        .truncate(),
                )
                .child(dynamic(move || {
                    if let Some(render) = stats.get() {
                        return render
                            .render(host, stats_key.to_string(), call.get())
                            .into_element();
                    }
                    call.get()
                        .stats
                        .map(|content| content.render(host, format!("stats:{stats_key}")))
                        .unwrap_or_else(|| dynamic(|| ()).into_element())
                })),
        )
}

fn row_layout() -> View {
    view()
        .min_w(px(0.))
        .min_h(px(36.))
        .flex_row()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(6.))
        .text_color(theme::foreground)
}

fn disclosure(expanded: Memo<bool>) -> View {
    row_layout()
        .role(AccessibilityRole::Button)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(expanded.get()),
            ..AccessibilityState::default()
        })
        .focusable(true)
        .cursor_pointer()
        .hover(|s| s.bg(|| theme::button_hover(AdaptiveColor::TRANSPARENT)))
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(2.))
                .outline_color(theme::focus)
        })
}

fn chevron(expanded: Memo<bool>) -> impl IntoElement {
    view().flex_shrink_0().text_color(secondary).child(
        crate::icon(move || {
            if expanded.get() {
                "chevronDown"
            } else if nsh_core::element::layout_rtl() {
                "chevronLeft"
            } else {
                "chevronRight"
            }
        })
        .size(crate::IconSize::Xsm)
        .color(crate::IconColor::Inherit),
    )
}

fn summary_text(value: Memo<SharedString>) -> Text {
    text(value)
        .flex_1()
        .min_w(px(0.))
        .truncate()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme::foreground)
}

fn secondary() -> AdaptiveColor {
    AdaptiveColor::rgb(0x525252, 0xc9c9c9)
}

fn added_color() -> AdaptiveColor {
    AdaptiveColor::rgb(0x146b43, 0x83d9a8)
}

fn status_text(
    status: Memo<ChatToolCallStatus>,
    chinese: Memo<bool>,
    error: impl Fn() -> Option<SharedString> + Copy + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .flex_shrink_0()
        .gap(px(4.))
        .text_size(px(12.))
        .text_color(move || match status.get() {
            ChatToolCallStatus::Complete => added_color(),
            ChatToolCallStatus::Error => theme::danger(),
            _ => secondary(),
        })
        .child(
            text(move || match status.get() {
                ChatToolCallStatus::Complete => "✓",
                ChatToolCallStatus::Error => "×",
                ChatToolCallStatus::Pending => "○",
                ChatToolCallStatus::Running => "◔",
            })
            .accessibility_elements_hidden(true)
            .tooltip(
                nsh_base::tooltip()
                    .disabled(move || error().is_none())
                    .child(text(move || error().unwrap_or_default())),
            ),
        )
        .child(text(move || status_label(status.get(), chinese.get())))
}

fn call_title(call: &ChatToolCallItem) -> SharedString {
    match &call.target {
        Some(target) => format!("{} · {target}", call.name).into(),
        None => call.name.clone(),
    }
}

fn group_count(count: usize, chinese: bool) -> SharedString {
    if chinese {
        format!("{count} 次工具调用").into()
    } else {
        format!("{count} tool calls").into()
    }
}

fn error_text(call: &ChatToolCallItem) -> Option<&SharedString> {
    call.error_message
        .as_ref()
        .filter(|_| call.status == ChatToolCallStatus::Error)
}

fn call_status(call: &ChatToolCallItem, chinese: bool) -> SharedString {
    let status = status_label(call.status, chinese);
    match error_text(call) {
        Some(error) => format!("{status} · {error}").into(),
        None => status.into(),
    }
}

fn status_label(status: ChatToolCallStatus, chinese: bool) -> &'static str {
    use ChatToolCallStatus::{Complete, Error, Pending, Running};
    match (status, chinese) {
        (Pending, false) => "Pending",
        (Running, false) => "Running",
        (Complete, false) => "Complete",
        (Error, false) => "Failed",
        (Pending, true) => "等待中",
        (Running, true) => "运行中",
        (Complete, true) => "已完成",
        (Error, true) => "失败",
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
