use super::field::local;
use crate::{TextColor, TextSize, TextType, TextWeight};
use nsh_core::{WebElement, prelude::*};
use std::time::Duration;

const ONE_SECOND_MS: u64 = 1000;
const ONE_MINUTE_MS: u64 = 60 * ONE_SECOND_MS;
const ONE_HOUR_SECS: u64 = 3600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TimerFormat {
    #[default]
    Elapsed,
    Clock,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TimerProps {
    /// Unix time in milliseconds when the measured operation began.
    /// Omit to start counting from mount.
    pub start_time: Prop<Option<f64>>,
    /// Duration representation: compact elapsed units or stopwatch clock.
    #[prop(default)]
    pub format: Prop<TimerFormat>,
    #[prop(rename = "type", default = TextType::Supporting)]
    pub text_type: Prop<TextType>,
    pub size: Prop<Option<TextSize>>,
    #[prop(default = TextColor::Secondary)]
    pub color: Prop<TextColor>,
    pub weight: Prop<Option<TextWeight>>,
}

pub(crate) fn format_timer(elapsed_ms: u64, format: TimerFormat, zh: bool) -> (String, String) {
    let elapsed_secs = elapsed_ms / ONE_SECOND_MS;
    if format == TimerFormat::Clock {
        let hours = elapsed_secs / ONE_HOUR_SECS;
        let minutes = (elapsed_secs % ONE_HOUR_SECS) / 60;
        let seconds = elapsed_secs % 60;
        let display = if hours > 0 {
            format!("{hours}:{minutes:02}:{seconds:02}")
        } else {
            format!("{minutes}:{seconds:02}")
        };
        return (display, format!("PT{elapsed_secs}S"));
    }

    if elapsed_secs < 60 {
        let display = if zh {
            format!("{elapsed_secs}秒")
        } else {
            format!("{elapsed_secs}s")
        };
        return (display, format!("PT{elapsed_secs}S"));
    }

    let total_minutes = elapsed_secs / 60;
    if total_minutes < 60 {
        let seconds = elapsed_secs % 60;
        let display = if zh {
            format!("{total_minutes}分{seconds}秒")
        } else {
            format!("{total_minutes}m {seconds}s")
        };
        return (display, format!("PT{elapsed_secs}S"));
    }

    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    let represented = total_minutes * 60;
    let display = if zh {
        format!("{hours}小时{minutes:02}分")
    } else {
        format!("{hours}h {minutes:02}m")
    };
    (display, format!("PT{represented}S"))
}

fn delay_until_next_tick(now_ms: f64, start_ms: f64, elapsed_ms: u64, format: TimerFormat) -> u64 {
    if now_ms < start_ms {
        let wait = (start_ms - now_ms).ceil() as u64 + ONE_SECOND_MS;
        return wait.min(i32::MAX as u64);
    }
    let precision = if format == TimerFormat::Elapsed && elapsed_ms >= ONE_HOUR_SECS * ONE_SECOND_MS
    {
        ONE_MINUTE_MS
    } else {
        ONE_SECOND_MS
    };
    precision - (elapsed_ms % precision)
}

/// Live elapsed duration counter for ongoing operations.
#[component]
pub fn Timer(props: TimerProps) -> impl IntoElement {
    let mount_time = stored(nsh_core::time::unix_ms());
    let now = signal(mount_time.get());
    let resolved_start = computed(move || {
        props
            .start_time
            .get()
            .filter(|t| t.is_finite())
            .unwrap_or_else(|| mount_time.get())
    });
    let elapsed_ms = computed(move || (now.get() - resolved_start.get()).max(0.) as u64);
    effect(move || {
        let _ = (resolved_start.get(), props.format.get());
        now.set(nsh_core::time::unix_ms());
    });
    effect(move || {
        let current = now.get();
        let start = resolved_start.get();
        let elapsed = (current - start).max(0.) as u64;
        let wait_ms = delay_until_next_tick(current, start, elapsed, props.format.get());
        let handle = nsh_core::element::set_timeout(Duration::from_millis(wait_ms), move || {
            now.set(nsh_core::time::unix_ms());
        });
        cleanup(move || handle.cancel());
    });
    let presentation =
        computed(move || format_timer(elapsed_ms.get(), props.format.get(), local("en", "zh") == "zh"));
    let elapsed_dir = move || {
        if props.format.get() == TimerFormat::Elapsed {
            match super::i18n::get_locale_direction(&super::i18n::current_locale()) {
                crate::TextDirection::Rtl => LayoutDirection::Rtl,
                crate::TextDirection::Ltr => LayoutDirection::Ltr,
            }
        } else if super::field::effective_rtl() {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        }
    };
    view()
        .web_element(WebElement::Time)
        .label(move || presentation.get().0)
        .direction(elapsed_dir)
        .style_with(|s| s.tabular_nums())
        .child(
            crate::text(move || presentation.get().0)
                .text_type(props.text_type)
                .size(props.size)
                .color(move || Some(props.color.get()))
                .weight(props.weight)
                .has_tabular_numbers(true),
        )
        .child(dynamic(move || {
            let iso = presentation.get().1;
            view()
                .size(px(0.))
                .invisible()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .test_id(&format!("astryx-datetime:{iso}"))
        }))
}
