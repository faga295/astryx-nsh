//! Voice dictation toggle button for chat composers with equalizer feedback.
use super::field::local;
use crate::{ButtonSize, ButtonVariant, IconSize, NodeContent, button, icon, theme};
use nsh_core::{TransformOrigin, color::Rgba, prelude::*};

const BAR_COUNT: usize = 5;
const BAR_MIN_SCALE: f32 = 0.08;

/// Control size for ChatDictationButton.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatDictationSize {
    Sm,
    #[default]
    Md,
}

impl ChatDictationSize {
    fn button_size(self) -> ButtonSize {
        match self {
            Self::Sm => ButtonSize::Sm,
            Self::Md => ButtonSize::Md,
        }
    }

    fn icon_size(self) -> IconSize {
        match self {
            Self::Sm => IconSize::Sm,
            Self::Md => IconSize::Md,
        }
    }

    fn bar_metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Sm => (2.0, 1.5, 14.0),
            Self::Md => (2.5, 2.0, 18.0),
        }
    }
}

/// Live dictation state passed from `useSpeechRecognition` / `useChatDictation` or custom host hooks.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct ChatDictationState {
    /// Whether speech recognition is supported in the current runtime.
    #[prop(default)]
    pub is_supported: bool,
    /// Whether recognition is currently active.
    #[prop(default)]
    pub is_listening: bool,
    /// Whether speech is currently detected.
    pub is_speaking: Option<bool>,
    /// Normalized microphone volume level (0.0..=1.0).
    pub volume: Option<f32>,
    /// Calibrated frequency band levels (0.0..=1.0).
    pub bands: Option<Vec<f32>>,
    /// Uncalibrated frequency band levels.
    pub raw_bands: Option<Vec<f32>>,
    /// Current interim transcript text.
    pub interim_transcript: Option<SharedString>,
}

/// Props for ChatDictationButton.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatDictationButtonProps {
    /// Dictation state snapshot (support, listening status, volume and frequency bands).
    pub dictation: Prop<Option<ChatDictationState>>,
    /// Button size (`sm` or `md`). Defaults to `md`.
    #[prop(default)]
    pub size: Prop<ChatDictationSize>,
    /// Hide the button when dictation is unsupported; when false, renders disabled. Defaults to true.
    #[prop(default = true)]
    pub is_hidden_when_unsupported: Prop<bool>,
    /// Accessible label override.
    pub label: Prop<Option<SharedString>>,
}

/// Events emitted by ChatDictationButton.
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatDictationButtonEvent {
    /// Emitted when the user activates the dictation toggle button.
    Toggle,
}

fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn bar_color(volume: f32) -> AdaptiveColor {
    let accent = theme::accent();
    if volume < 0.2 {
        return accent;
    }
    let danger = theme::danger();
    let t = ((volume - 0.2) / 0.1).clamp(0.0, 1.0);
    AdaptiveColor::new(
        lerp_rgba(accent.light.into(), danger.light.into(), t),
        lerp_rgba(accent.dark.into(), danger.dark.into(), t),
    )
}

fn bar_scale(band: f32) -> f32 {
    let boosted = (band / 0.2).max(0.0).sqrt().min(1.0);
    BAR_MIN_SCALE + boosted * (1.0 - BAR_MIN_SCALE)
}

/// Ghost icon button that toggles speech dictation and visualizes live mic bands while listening.
#[component]
pub fn ChatDictationButton(
    props: ChatDictationButtonProps,
    cx: Scope<ChatDictationButtonEvent>,
) -> impl IntoElement {
    let is_supported = move || props.dictation.get().is_some_and(|d| d.is_supported);
    let is_listening = move || props.dictation.get().is_some_and(|d| d.is_listening);
    let volume = move || {
        props
            .dictation
            .get()
            .and_then(|d| d.volume)
            .unwrap_or(0.0)
    };
    let accessible_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                if is_listening() {
                    local("Stop dictation", "停止语音输入")
                } else {
                    local("Start dictation", "开始语音输入")
                }
                .into()
            })
    };

    when(
        move || !props.is_hidden_when_unsupported.get() || is_supported(),
        move || {
            view()
                .relative()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(
                    button(accessible_label)
                        .variant(ButtonVariant::Ghost)
                        .size(move || props.size.get().button_size())
                        .is_icon_only(true)
                        .is_disabled(move || !is_supported())
                        .icon(move || {
                            (!is_listening()).then(|| {
                                let icon_size = props.size.get().icon_size();
                                NodeContent::new(move || icon("microphone").size(icon_size))
                            })
                        })
                        .on_click(move || {
                            cx.emit(ChatDictationButtonEvent::Toggle);
                        }),
                )
                .child(when(is_listening, move || {
                    let mut bars = view()
                        .absolute()
                        .inset_0()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap(move || px(props.size.get().bar_metrics().1))
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true);

                    for index in 0..BAR_COUNT {
                        bars = bars.child(
                            view()
                                .rounded_full()
                                .w(move || px(props.size.get().bar_metrics().0))
                                .h(move || px(props.size.get().bar_metrics().2))
                                .style_with(move |s| {
                                    let s = s
                                        .transform_origin(TransformOrigin {
                                            x: relative(0.5),
                                            y: relative(0.5),
                                            z: px(0.),
                                        })
                                        .scale_y(move || {
                                            let band = props
                                                .dictation
                                                .get()
                                                .and_then(|d| d.bands)
                                                .and_then(|b| b.get(index).copied())
                                                .unwrap_or(0.0);
                                            bar_scale(band)
                                        });
                                    if reduce_motion() {
                                        s.transition_none()
                                    } else {
                                        s.transition()
                                            .duration(60.)
                                            .ease_bezier(0.0, 0.0, 0.58, 1.0)
                                    }
                                })
                                .bg(move || bar_color(volume())),
                        );
                    }
                    bars
                }))
        },
    )
}
