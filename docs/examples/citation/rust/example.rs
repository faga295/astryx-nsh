use astryx_nsh::{CitationSource, CitationVariant, citation};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(citation().number(1u32).source(CitationSource {
            title: Some("Annual report".into()),
            url: Some("https://example.org/report".into()),
            ..Default::default()
        }))
        .child(
            citation()
                .number(2u32)
                .variant(CitationVariant::Number)
                .source(CitationSource {
                    title: Some("Appendix".into()),
                    ..Default::default()
                }),
        )
}
