use astryx_nsh::{LightboxMedia, LightboxMediaList, NodeContent, button, lightbox};
use nsh_core::prelude::*;

const SAMPLE_SLIDE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 200'%3E%3Crect width='320' height='200' rx='16' fill='%23f1f1f1'/%3E%3Crect x='24' y='24' width='272' height='152' rx='10' fill='%23ffffff' stroke='%23d4d4d4'/%3E%3Ccircle cx='160' cy='100' r='28' fill='%231b1b1b'/%3E%3C/svg%3E";

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let index = signal(0u32);
    view()
        .gap(px(12.))
        .child(button("Open lightbox").on_click(move || open.set(true)))
        .child(
            lightbox()
                .is_open(open)
                .index(move || Some(index.get()))
                .has_zoom(true)
                .media(LightboxMediaList(vec![
                    LightboxMedia {
                        src: SAMPLE_SLIDE.into(),
                        alt: "Astryx mark".into(),
                        caption: Some(NodeContent::Text("Astryx icon preview".into())),
                        media_type: None,
                    },
                    LightboxMedia {
                        src: SAMPLE_SLIDE.into(),
                        alt: "Second slide".into(),
                        caption: Some(NodeContent::Text("Gallery navigation".into())),
                        media_type: None,
                    },
                ]))
                .on_open_change(move |next: &bool| open.set(*next))
                .on_index_change(move |i: &u32| index.set(*i)),
        )
}
