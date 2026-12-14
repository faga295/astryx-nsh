use super::node_content::NodeContent;
use crate::theme;
use nsh_core::prelude::*;

/// Foreground for an inline code fragment.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CodeColor {
    #[default]
    Primary,
    Secondary,
    Inherit,
}

/// Omit size to use the Neutral code scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CodeSize {
    Inherit,
}

/// Base writing direction. Inline code uses left-to-right text by default.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CodeDirection {
    #[default]
    Ltr,
    Rtl,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeProps {
    /// Identifier on the native element.
    pub id: Prop<Option<SharedString>>,
    /// Inline text, numbers, or native rich content.
    pub children: Prop<NodeContent>,
    /// Foreground; defaults to primary.
    #[prop(default)]
    pub color: Prop<CodeColor>,
    /// Use inherit to follow the surrounding font size.
    pub size: Prop<Option<CodeSize>>,
    /// Override the default direction inside surrounding bidirectional text.
    #[prop(default)]
    pub dir: Prop<CodeDirection>,
}

/// An inline code fragment with a monospace face and a muted background.
#[component]
pub fn Code(props: CodeProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let children = props.children;
    let scalar = computed(move || super::text::scalar_text(&children.get()));
    dynamic(move || {
        let run = text(move || scalar.get().unwrap_or_default())
            .child(dynamic(move || {
                scalar
                    .get()
                    .is_none()
                    .then(|| children.get().render(host, "children"))
            }))
            .self_start()
            .max_w(relative(1.))
            .style_with(move |style| {
                style.writing_direction(match props.dir.get() {
                    CodeDirection::Ltr => WritingDirection::Ltr,
                    CodeDirection::Rtl => WritingDirection::Rtl,
                    CodeDirection::Auto => WritingDirection::Auto,
                })
            })
            .font_family(|| {
                nsh_core::element::tokens().font("font-mono").map_or_else(
                    || SharedString::new_static("monospace"),
                    |font| SharedString::from(font.to_string()),
                )
            })
            .bg(|| {
                use super::media_theme::{ResolvedMediaSide, current_media_side};
                let base = theme::adaptive(
                    "astryx-background-muted",
                    AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
                );
                match current_media_side() {
                    Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
                    Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
                    None => base,
                }
            })
            .px(px(4.))
            .rounded(px(4.))
            .style_when(move || props.size.get().is_none(), |s| s.text_size(px(14.)))
            .style_with(move |style| match props.color.get() {
                CodeColor::Primary => {
                    if theme::inherits_surface_foreground() {
                        style
                    } else {
                        style.text_color(theme::foreground())
                    }
                }
                CodeColor::Secondary => style.text_color(theme::secondary_foreground()),
                CodeColor::Inherit => style,
            });
        if let Some(id) = props.id.get() {
            run.native_id(&id)
        } else {
            run
        }
    })
}
