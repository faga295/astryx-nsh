use crate::{NodeContent, theme};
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
    view()
        .web_element(WebElement::Blockquote)
        .border_s(px(2.))
        .border_s_color(theme::adaptive(
            "astryx-border-emphasized",
            AdaptiveColor::rgb(0xd4d4d4, 0x525252),
        ))
        .ps(px(16.))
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
