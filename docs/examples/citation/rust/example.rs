use astryx_nsh::{
    CitationSource, CitationVariant, IconSize, NodeContent, StackDirection, StackWrap, TextColor,
    TextType, citation, icon, stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(6.0)
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Label variant")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        stack()
                            .direction(StackDirection::Horizontal)
                            .gap(2.0)
                            .wrap(StackWrap::Wrap)
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("React Documentation".into()),
                                        url: Some("https://react.dev".into()),
                                        ..Default::default()
                                    })
                                    .number(1u32)
                                    .variant(CitationVariant::Label),
                            )
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("GitHub".into()),
                                        url: Some("https://github.com".into()),
                                        icon: Some(NodeContent::new(|| {
                                            icon("code").size(IconSize::Xsm)
                                        })),
                                        ..Default::default()
                                    })
                                    .number(2u32)
                                    .variant(CitationVariant::Label),
                            )
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("Internal reference".into()),
                                        ..Default::default()
                                    })
                                    .number(3u32)
                                    .variant(CitationVariant::Label),
                            ),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Number variant")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        stack()
                            .direction(StackDirection::Horizontal)
                            .gap(2.0)
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("TypeScript Handbook".into()),
                                        url: Some("https://typescriptlang.org".into()),
                                        ..Default::default()
                                    })
                                    .number(1u32)
                                    .variant(CitationVariant::Number),
                            )
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("MDN Web Docs".into()),
                                        url: Some("https://developer.mozilla.org".into()),
                                        ..Default::default()
                                    })
                                    .number(2u32)
                                    .variant(CitationVariant::Number),
                            )
                            .child(
                                citation()
                                    .source(CitationSource {
                                        title: Some("W3C Specification".into()),
                                        ..Default::default()
                                    })
                                    .number(3u32)
                                    .variant(CitationVariant::Number),
                            ),
                    ),
            ),
    )
}
