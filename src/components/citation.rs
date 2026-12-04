use crate::{NodeContent, theme};
use nsh_core::{element::ImageSrc, prelude::*};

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

/// An inline source reference, optionally linked to its document.
#[component]
pub fn Citation(props: CitationProps, cx: Scope<NoEvent>) -> impl IntoElement {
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
    let surface = move || {
        view()
            .self_start()
            .items_center()
            .flex_row()
            .gap(px(4.))
            .text_size(px(12.))
            .label(move || {
                format!(
                    "{} {}, {}",
                    super::field::local("Citation", "引用"),
                    props.number.get(),
                    title()
                )
            })
            .tooltip(super::field::tip(title))
            .style_with(move |s| {
                if numbered() {
                    s.text_color(theme::accent())
                } else {
                    s.min_h(px(20.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme::border())
                        .px(px(6.))
                        .text_color(theme::secondary_foreground())
                }
            })
            .child(dynamic(move || {
                if numbered() {
                    return None;
                }
                let source = props.source.get();
                let logo = match source.icon {
                    Some(NodeContent::Text(url)) => {
                        image(ImageSrc::from(source.src.unwrap_or(url)))
                            .size(px(12.))
                            .into_element()
                    }
                    Some(icon) => icon.render(cx.__host(), "icon"),
                    None => image(ImageSrc::from(source.src?))
                        .size(px(12.))
                        .into_element(),
                };
                Some(
                    view()
                        .size(px(16.))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .accessibility_elements_hidden(true)
                        .child(logo),
                )
            }))
            .child(text(move || {
                if numbered() {
                    props.number.get().to_string().into()
                } else {
                    title()
                }
            }))
    };
    dynamic(move || {
        let surface = surface();
        if let Some(url) = href.get() {
            surface
                .role(AccessibilityRole::Link)
                .focusable(true)
                .__link_href(Some(url.clone()))
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(move |p: &PressEvent| {
                    super::interactive_card::activate(*p, None, Some(url.clone()))
                })
        } else {
            surface.role(AccessibilityRole::Group)
        }
    })
}
