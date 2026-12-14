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

pub(crate) fn current_media_scope() -> Option<MediaThemeScope> {
    use_context::<MediaThemeScope>()
}

pub(crate) fn has_media_theme_scope() -> bool {
    use_context::<MediaThemeScope>().is_some()
}

pub(crate) fn reset_media_theme_scope() {
    provide_context(MediaThemeScope(computed(|| None)));
}

#[derive(Clone, Debug, PartialEq, Props)]
struct MediaThemeRestoreProps {
    content: Prop<Option<crate::NodeContent>>,
}

#[component]
fn MediaThemeRestore(props: MediaThemeRestoreProps) -> impl IntoElement {
    match props.content.get_untracked() {
        Some(crate::NodeContent::Native(render)) => render(),
        _ => view().into_element(),
    }
}

/// Re-applies a captured ancestor `MediaThemeScope` inside a dedicated child
/// owner so an inline trigger keeps its outer surface theme while its parent
/// host resets `MediaThemeScope` for floating portal slots.
pub(crate) fn restore_media_theme_scope<E: IntoElement>(
    scope: Option<MediaThemeScope>,
    render: impl FnOnce() -> E + 'static,
) -> AnyElement {
    if let Some(scope) = scope {
        let render = std::cell::RefCell::new(Some(render));
        media_theme_restore()
            .content(Some(crate::NodeContent::new(move || {
                provide_context(scope);
                render
                    .borrow_mut()
                    .take()
                    .map_or_else(|| view().into_element(), |f| f().into_element())
            })))
            .into_element()
    } else {
        render().into_element()
    }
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
    theme::bind_surface_foreground_boundary(move || resolved.get().is_none());
    view()
        .style_when(
            move || resolved.get().is_some() || !theme::inherits_surface_foreground(),
            |s| s.text_color(theme::foreground),
        )
        .child(Children::from(props.children))
}
