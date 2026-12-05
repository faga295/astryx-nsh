use astryx_nsh::{LightboxMedia, LightboxMediaList, NodeContent, button, lightbox};
use nsh_core::prelude::*;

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
                        src: "/icon.svg".into(),
                        alt: "Astryx mark".into(),
                        caption: Some(NodeContent::Text("Astryx icon preview".into())),
                        media_type: None,
                    },
                    LightboxMedia {
                        src: "/icon.svg".into(),
                        alt: "Second slide".into(),
                        caption: Some(NodeContent::Text("Gallery navigation".into())),
                        media_type: None,
                    },
                ]))
                .on_open_change(move |next: &bool| open.set(*next))
                .on_index_change(move |i: &u32| index.set(*i)),
        )
}
