use astryx_nsh::{CitationSource, citation};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        citation().number(1u32).source(CitationSource {
            title: Some("Astryx Design".into()),
            url: Some("https://example.com".into()),
            ..Default::default()
        }),
    )
}
