use crate::{NodeContent, theme};
use super::field::effective_rtl;
use super::section::{apply_border_inline, apply_padding_inline};
use nsh_core::{LineHeight, WebElement, prelude::*};

#[derive(Clone, Debug, PartialEq, Props)]
pub struct BlockquoteProps {
    /// Quoted body content.
    pub children: Prop<Option<NodeContent>>,
    /// Optional attribution displayed below the quote.
    pub cite: Prop<Option<NodeContent>>,
}

/// Styled quotation with a leading accent border and optional attribution.
#[component]
pub fn Blockquote(props: BlockquoteProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    theme::enable_icon_foreground_inheritance();
    view()
        .web_element(WebElement::Blockquote)
        .style_with(|s| {
            let rtl = effective_rtl();
            let s = apply_border_inline(s, px(2.), px(0.), rtl);
            let s = apply_padding_inline(s, px(16.), px(0.), rtl);
            s.border_color(theme::adaptive(
                "astryx-border-emphasized",
                AdaptiveColor::rgb(0xd4d4d4, 0x525252),
            ))
        })
        .gap(px(8.))
        .text_size(px(14.))
        .line_height(LineHeight::Points(px(20.)))
        .text_color(theme::secondary_foreground)
        .child(dynamic(move || {
            props
                .children
                .get()
                .map(|content| content.render(host, "children"))
        }))
        .child(when(
            move || props.cite.get().is_some(),
            move || {
                view()
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(theme::secondary_foreground)
                    .child(dynamic(move || {
                        props
                            .cite
                            .get()
                            .map(|content| content.render(host, "cite"))
                    }))
            },
        ))
}
