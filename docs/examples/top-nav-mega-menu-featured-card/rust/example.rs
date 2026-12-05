use astryx_nsh::top_nav_mega_menu_featured_card;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(260.)).child(
        top_nav_mega_menu_featured_card()
            .title("What's new in 0.8")
            .description(Some("Unified components for desktop and web.".into()))
            .link_label(Some("Read notes".into()))
            .link_href(Some("https://astryx.atmeta.com".into())),
    )
}
