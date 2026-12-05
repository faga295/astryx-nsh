use astryx_nsh::{
    NodeContent, top_nav, top_nav_mega_menu, top_nav_mega_menu_featured_card,
    top_nav_mega_menu_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    top_nav().children(Some(NodeContent::new(|| {
        top_nav_mega_menu()
            .label("Products")
            .items(Some(NodeContent::new(|| {
                view()
                    .gap(px(8.))
                    .child(
                        top_nav_mega_menu_item()
                            .title("Design Tokens")
                            .description(Some("Colors and spacing".into())),
                    )
                    .child(
                        top_nav_mega_menu_item()
                            .title("Native Shell")
                            .description(Some("Cross-platform runtime".into())),
                    )
            })))
            .featured(Some(NodeContent::new(|| {
                top_nav_mega_menu_featured_card()
                    .title("What's new")
                    .description(Some("Explore the latest Astryx release.".into()))
            })))
    })))
}
