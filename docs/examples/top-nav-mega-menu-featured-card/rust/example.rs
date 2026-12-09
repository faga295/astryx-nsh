use astryx_nsh::top_nav_mega_menu_featured_card;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        top_nav_mega_menu_featured_card()
            .title("Introducing v2.0")
            .description(Some(
                "Our biggest release yet with new components, faster builds, and a refreshed design language.".into(),
            ))
            .link_label(Some("Explore the release".into()))
            .link_href(Some("#release".into())),
    )
}
