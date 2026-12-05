//! Inverted surface theming context for content rendered on dark or light media.
use crate::theme;
use nsh_core::prelude::*;

/// Surface luminance context, or `Off` to inherit the ambient theme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaThemeMode {
    #[default]
    Dark,
    Light,
    Auto,
    Off,
}

/// Fallback surface side used when `mode` is `Auto`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaThemeFallback {
    #[default]
    Dark,
    Light,
}

/// Resolved media luminance side active in a subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResolvedMediaSide {
    Dark,
    Light,
}

#[derive(Clone, Copy)]
pub(crate) struct MediaThemeScope(pub Memo<Option<ResolvedMediaSide>>);

pub(crate) fn current_media_side() -> Option<ResolvedMediaSide> {
    use_context::<MediaThemeScope>().and_then(|scope| scope.0.get())
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaThemeProps {
    /// Surface luminance context: `"dark"`, `"light"`, `"auto"`, or `"off"`.
    pub mode: Prop<MediaThemeMode>,
    /// Side used by `mode="auto"` when surface luminance cannot be sampled. Defaults to `"dark"`.
    #[prop(default)]
    pub fallback: Prop<MediaThemeFallback>,
    /// Subtree rendered inside this media theme scope.
    pub children: Prop<Children>,
}

/// Applies high-contrast inverted surface tokens without remounting children on mode switches.
#[component]
pub fn MediaTheme(props: MediaThemeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let resolved = computed(move || match props.mode.get() {
        MediaThemeMode::Dark => Some(ResolvedMediaSide::Dark),
        MediaThemeMode::Light => Some(ResolvedMediaSide::Light),
        MediaThemeMode::Off => None,
        MediaThemeMode::Auto => Some(match props.fallback.get() {
            MediaThemeFallback::Dark => ResolvedMediaSide::Dark,
            MediaThemeFallback::Light => ResolvedMediaSide::Light,
        }),
    });
    provide_context(MediaThemeScope(resolved));
    // Keep a single wrapper node across all mode transitions (including `off`) so
    // descendants preserve internal state and never remount.
    view()
        .text_color(theme::foreground)
        .child(Children::from(props.children))
}
