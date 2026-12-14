pub(super) mod format;
use super::field::local;
use crate::{NodeContent, TextColor, TextSize, TextType, TextWeight};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, locale_settings},
    prelude::*,
};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum TimestampValue {
    Numeric(f64),
    Iso(SharedString),
}
impl Default for TimestampValue {
    fn default() -> Self {
        Self::Iso(SharedString::default())
    }
}
impl JsValue for TimestampValue {
    fn ts_type(_: &mut TsTypes) -> String {
        "number | string".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            Ok(Self::Numeric(n))
        } else {
            SharedString::from_js(v).map(Self::Iso)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Numeric(n) => n.to_js(h),
            Self::Iso(v) => v.to_js(h),
        }
    }
}
impl TimestampValue {
    fn instant(&self, viewer: Tz) -> Option<DateTime<Utc>> {
        match self {
            Self::Numeric(n) if n.is_finite() => {
                DateTime::from_timestamp_millis(if *n < 1e12 { n * 1000. } else { *n } as i64)
            }
            Self::Numeric(_) => None,
            Self::Iso(s) => format::parse_iso(s.trim(), viewer),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TimestampAbsoluteFormat {
    #[default]
    Full,
    Date,
    #[prop(rename = "date_long")]
    DateLong,
    #[prop(rename = "date_weekday")]
    DateWeekday,
    #[prop(rename = "date_time")]
    DateTime,
    Time,
    #[prop(rename = "system_date")]
    SystemDate,
    #[prop(rename = "system_date_time")]
    SystemDateTime,
    #[prop(rename = "system_time")]
    SystemTime,
    #[prop(rename = "unix_seconds")]
    UnixSeconds,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TimestampFormat {
    #[default]
    Auto,
    Relative,
    RelativeShort,
    Absolute(TimestampAbsoluteFormat),
}
impl JsValue for TimestampFormat {
    fn ts_type(t: &mut TsTypes) -> String {
        TimestampAbsoluteFormat::ts_type(t);
        t.declare("TimestampFormat", |_|"export type TimestampFormat = 'auto' | 'relative' | 'relative_short' | Exclude<TimestampAbsoluteFormat, 'full'>;".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("auto") => Ok(Self::Auto),
            Some("relative") => Ok(Self::Relative),
            Some("relative_short") => Ok(Self::RelativeShort),
            Some("full") => Err(v.expected("a visible timestamp format")),
            _ => TimestampAbsoluteFormat::from_js(v).map(Self::Absolute),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        SharedString::from(match self {
            Self::Auto => "auto",
            Self::Relative => "relative",
            Self::RelativeShort => "relative_short",
            Self::Absolute(f) => return f.to_js(h),
        })
        .to_js(h)
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TimestampTooltipEntry {
    #[prop(rename = "timezoneID")]
    pub timezone_id: Option<SharedString>,
    pub format: Option<TimestampAbsoluteFormat>,
    pub label: Option<SharedString>,
    pub is_copyable: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TimestampProps {
    pub value: Prop<TimestampValue>,
    #[prop(default)]
    pub format: Prop<TimestampFormat>,
    #[prop(rename = "timezoneID")]
    pub timezone_id: Prop<Option<SharedString>>,
    #[prop(default = 604800u32)]
    pub auto_threshold: Prop<u32>,
    #[prop(default = true)]
    pub has_tooltip: Prop<bool>,
    #[prop(default)]
    pub tooltip_entries: Prop<Vec<TimestampTooltipEntry>>,
    #[prop(default)]
    pub is_timezone_shown: Prop<bool>,
    #[prop(default)]
    pub is_live: Prop<bool>,
    #[prop(rename="type",default=TextType::Supporting)]
    pub text_type: Prop<TextType>,
    pub size: Prop<Option<TextSize>>,
    pub color: Prop<Option<TextColor>>,
    pub weight: Prop<Option<TextWeight>>,
}
fn zone(name: Option<&str>, viewer: Tz) -> Tz {
    name.and_then(|v| v.parse().ok()).unwrap_or(viewer)
}
/// An instant displayed in the viewer’s language, with a named zone or a live relative reading.
#[component]
pub fn Timestamp(props: TimestampProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let viewer = computed(|| {
        locale_settings()
            .time_zone
            .as_str()
            .parse::<Tz>()
            .unwrap_or(chrono_tz::UTC)
    });
    let instant = computed(move || props.value.get().instant(viewer.get()));
    let language = computed(|| {
        nsh_core::element::locale()
            .as_str()
            .parse::<icu_locale_core::Locale>()
            .unwrap_or(icu_locale_core::Locale::UNKNOWN)
    });
    let display_zone = computed(move || zone(props.timezone_id.get().as_deref(), viewer.get()));
    let now = signal(nsh_core::time::unix_ms());
    let seconds = computed(move || {
        instant.get().map_or(0, |i| {
            ((now.get() - i.timestamp_millis() as f64) / 1000.).round() as i64
        })
    });
    let effective = computed(move || match props.format.get() {
        TimestampFormat::Auto
            if seconds.get().unsigned_abs() <= u64::from(props.auto_threshold.get()) =>
        {
            TimestampFormat::Relative
        }
        TimestampFormat::Auto => TimestampFormat::Absolute(TimestampAbsoluteFormat::DateTime),
        other => other,
    });
    let focused = signal(false);
    effect(move || {
        // Changing the input or the live flag reads a fresh clock even after a long idle period.
        let _ = (
            instant.get(),
            props.is_live.get(),
            props.format.get(),
            focused.get(),
        );
        if !focused.get_untracked() {
            now.set(nsh_core::time::unix_ms());
        }
    });
    effect(move || {
        if !props.is_live.get()
            || focused.get()
            || instant.get().is_none()
            || matches!(effective.get(), TimestampFormat::Absolute(_))
        {
            return;
        }
        let delay = match seconds.get().unsigned_abs() {
            0..60 => 1,
            60..3600 => 30,
            3600..86400 => 60,
            _ => 300,
        };
        let handle = nsh_core::element::set_timeout(Duration::from_secs(delay), move || {
            now.set(nsh_core::time::unix_ms())
        });
        cleanup(move || handle.cancel());
    });
    let display = computed(move || {
        let Some(i) = instant.get() else {
            return String::new();
        };
        match effective.get() {
            TimestampFormat::Absolute(f) => format::absolute(
                i.with_timezone(&display_zone.get()),
                f,
                &language.get(),
                props.is_timezone_shown.get(),
                false,
            ),
            rel => format::relative(
                seconds.get(),
                rel == TimestampFormat::RelativeShort,
                &language.get(),
            ),
        }
    });
    let content = move || {
        let wrapper = element_ref();
        wrapper.on_focus_in(move || focused.set(true));
        wrapper.on_focus_out(move || focused.set(false));
        view()
            .element_ref(&wrapper)
            .app_class(Some("w-fit".into()))
            .max_w(relative(1.))
            .label(move || {
                let label = display.get();
                if matches!(effective.get(), TimestampFormat::Absolute(_)) {
                    return label;
                }
                instant.get().map_or(label.clone(), |i| {
                    format!(
                        "{label}, {}",
                        format::absolute(
                            i.with_timezone(&viewer.get()),
                            TimestampAbsoluteFormat::Full,
                            &language.get(),
                            true,
                            true
                        )
                    )
                })
            })
            .child(
                crate::text(move || display.get())
                    .text_type(props.text_type)
                    .size(props.size)
                    .color(props.color)
                    .weight(props.weight),
            )
    };
    when(
        move || instant.get().is_some(),
        move || {
            dynamic(move || {
                let entries = props.tooltip_entries.get();
                if !props.has_tooltip.get()
                    || entries.is_empty() && matches!(effective.get(), TimestampFormat::Absolute(_))
                {
                    return content().into_element();
                }
                crate::hover_card()
                    .children(Some(NodeContent::new(content)))
                    .content(NodeContent::new(move || {
                        let Some(i) = instant.get() else {
                            return view();
                        };
                        let mut entries = props.tooltip_entries.get();
                        if entries.is_empty() {
                            entries.push(TimestampTooltipEntry {
                                timezone_id: Some("local".into()),
                                is_copyable: Some(true),
                                ..Default::default()
                            });
                        }
                        view()
                            .gap(px(4.))
                            .children(entries.into_iter().map(|entry| {
                                let zone = match entry.timezone_id.as_deref() {
                                    None => display_zone.get(),
                                    x => zone(x, viewer.get()),
                                };
                                let value = format::absolute(
                                    i.with_timezone(&zone),
                                    entry.format.unwrap_or_default(),
                                    &language.get(),
                                    true,
                                    false,
                                );
                                let label =
                                    entry.label.unwrap_or_else(|| zone.name().to_owned().into());
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(text(label.clone()))
                                    .child(text(value.clone()))
                                    .child((entry.is_copyable == Some(true)).then(|| {
                                        crate::icon_button(
                                            format!("{} {label}", local("Copy", "复制")),
                                            crate::NodeContent::new(|| {
                                                crate::icon("copy").size(crate::IconSize::Sm)
                                            }),
                                        )
                                        .on_click(
                                            move || {
                                                let job = set_clipboard_text(value.clone());
                                                spawn(async move {
                                                    let result = job.await;
                                                    announce_for_accessibility(
                                                if result
                                                    == nsh_core::element::ClipboardWrite::Failed
                                                {
                                                    local("Copy failed", "复制失败")
                                                } else {
                                                    local("Copied", "已复制")
                                                },
                                            );
                                                });
                                            },
                                        )
                                    }))
                            }))
                    }))
                    .into_element()
            })
        },
    )
}
