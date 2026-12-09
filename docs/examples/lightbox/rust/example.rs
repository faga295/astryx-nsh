use astryx_nsh::{LightboxMedia, LightboxMediaList, NodeContent, button, lightbox};
use nsh_core::prelude::*;

const SAMPLE_IMAGE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 200'%3E%3Crect width='320' height='200' rx='16' fill='%23e8f2fc'/%3E%3Ccircle cx='252' cy='52' r='22' fill='%23f6d365'/%3E%3Cpath d='M0 132 Q80 112 160 132 T320 132 L320 200 L0 200 Z' fill='%234a90d9'/%3E%3Cpath d='M0 156 Q90 144 180 158 T320 154 L320 200 L0 200 Z' fill='%23e9d8a6'/%3E%3C/svg%3E";

pub fn scene() -> impl IntoElement {
    let is_open = signal(false);
    view()
        .gap(px(12.))
        .p(px(24.))
        .child(button("View image").on_click(move || is_open.set(true)))
        .child(
            lightbox()
                .is_open(is_open)
                .media(LightboxMediaList(vec![LightboxMedia {
                    src: SAMPLE_IMAGE.into(),
                    alt: "Coastal shoreline with ocean waves".into(),
                    caption: Some(NodeContent::Text(
                        "A scenic coastline with waves rolling onto a sandy beach beneath a clear sky."
                            .into(),
                    )),
                    media_type: None,
                }]))
                .on_open_change(move |next: &bool| is_open.set(*next)),
        )
}
