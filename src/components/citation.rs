use super::{
    field::{accent_muted, control_surface, effective_rtl, inline_row, local, tip},
    interaction::{self, FocusRingTone},
    media_theme::{ResolvedMediaSide, current_media_side},
};
use crate::{NodeContent, theme};
use nsh_core::{LineHeight, element::ImageSrc, prelude::*};

#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CitationSource {
    pub title: Option<SharedString>,
    pub url: Option<SharedString>,
    pub src: Option<SharedString>,
    pub icon: Option<NodeContent>,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, PropEnum)]
pub enum CitationVariant {
    #[default]
    Label,
    Number,
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CitationProps {
    pub source: Prop<CitationSource>,
    pub number: Prop<u32>,
    #[prop(default)]
    pub variant: Prop<CitationVariant>,
}

/// Upstream Neutral `--color-border`: `rgba(0,0,0,0.08)` light / `rgba(255,255,255,0.1)` dark.
fn citation_border() -> AdaptiveColor {
    let base = theme::adaptive(
        "astryx-border-subtle",
        AdaptiveColor::new(
            rgb(0).opacity(20. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ),
    );
    match current_media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

fn is_renderable_icon(icon: &NodeContent) -> bool {
    match icon {
        NodeContent::Empty => false,
        NodeContent::Bool(b) => *b,
        NodeContent::Text(s) => !s.is_empty(),
        NodeContent::List(items) => items.iter().any(is_renderable_icon),
        _ => true,
    }
}

/// An inline source reference, optionally linked to its document.
#[component]
pub fn Citation(props: CitationProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let title = move || {
        props
            .source
            .get()
            .title
            .unwrap_or_else(|| props.number.get().to_string().into())
    };
    let href = computed(move || {
        props
            .source
            .get()
            .url
            .filter(|s| super::valid_destination(s))
    });
    let numbered = move || props.variant.get() == CitationVariant::Number;
    let has_icon = move || {
        if numbered() {
            return false;
        }
        let source = props.source.get();
        source.icon.as_ref().is_some_and(is_renderable_icon)
            || source.src.as_ref().is_some_and(|s| !s.is_empty())
    };

    let surface = move |is_linked: bool| {
        let base = view()
            .items_center()
            .gap(px(4.))
            .text_size(px(12.))
            .line_height(LineHeight::Points(px(20.)))
            .label(move || {
                format!(
                    "{} {}, {}",
                    local("Citation", "引用"),
                    props.number.get(),
                    title()
                )
            })
            .tooltip(tip(title))
            .style_with(move |s| {
                let s = inline_row(s, effective_rtl());
                if numbered() {
                    let s = s
                        .justify_center()
                        .min_w(px(20.))
                        .h(px(20.))
                        .px(px(4.))
                        .rounded(theme::radius_full())
                        .bg(accent_muted())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::secondary_foreground_elevated());
                    if is_linked {
                        theme::transition_colors(s, theme::MotionSpec::FAST_MAX)
                    } else {
                        s
                    }
                } else {
                    let s = s
                        .h(px(20.))
                        .ms(px(2.))
                        .max_w(px(180.))
                        .overflow_hidden()
                        .rounded(theme::radius_element())
                        .border_1()
                        .border_color(citation_border())
                        .pe(px(8.))
                        .ps(px(if has_icon() { 2. } else { 8. }))
                        .text_color(theme::secondary_foreground());
                    if is_linked {
                        theme::transition_colors(s, theme::MotionSpec::FAST_MAX)
                    } else {
                        s
                    }
                }
            })
            .child(dynamic(move || {
                if numbered() {
                    return None;
                }
                let source = props.source.get();
                let logo = match source.icon.filter(is_renderable_icon) {
                    Some(NodeContent::Text(url)) => {
                        image(ImageSrc::from(
                            source.src.filter(|s| !s.is_empty()).unwrap_or(url),
                        ))
                        .size(px(12.))
                        .into_element()
                    }
                    Some(icon) => icon.render(cx.__host(), "icon"),
                    None => image(ImageSrc::from(source.src.filter(|s| !s.is_empty())?))
                        .size(px(12.))
                        .into_element(),
                };
                Some(
                    view()
                        .size(px(16.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(control_surface)
                        .border_1()
                        .border_color(citation_border)
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .accessibility_elements_hidden(true)
                        .child(logo),
                )
            }))
            .child(
                text(move || {
                    if numbered() {
                        props.number.get().to_string().into()
                    } else {
                        title()
                    }
                })
                .style_when(move || !numbered(), |s| s.min_w(px(0.)).truncate()),
            );

        if is_linked {
            base.cursor(Cursor::Pointer)
                .hover(move |s| {
                    s.bg(move || {
                        if numbered() {
                            theme::button_hover(accent_muted())
                        } else {
                            theme::button_hover(interaction::transparent_fill())
                        }
                    })
                    .text_color(move || {
                        if numbered() {
                            theme::secondary_foreground_elevated()
                        } else {
                            theme::foreground()
                        }
                    })
                })
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        } else {
            base.cursor(Cursor::Default)
        }
    };

    dynamic(move || {
        if let Some(url) = href.get() {
            surface(true)
                .role(AccessibilityRole::Link)
                .focusable(true)
                .__link_href(Some(url.clone()))
                .on_press(move |p: &PressEvent| {
                    super::interactive_card::activate(*p, None, Some(url.clone()))
                })
        } else {
            surface(false).role(AccessibilityRole::Group)
        }
    })
}
