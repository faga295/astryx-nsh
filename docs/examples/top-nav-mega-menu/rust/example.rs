use astryx_nsh::{
    IconSize, NodeContent, icon, stack, top_nav, top_nav_heading, top_nav_item, top_nav_mega_menu,
    top_nav_mega_menu_featured_card, top_nav_mega_menu_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .width(DefiniteLength::from(px(600.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                top_nav()
                    .label(Some("Mega menu demo".into()))
                    .heading(Some(NodeContent::new(|| {
                        top_nav_heading().heading(Some("DevTools".into()))
                    })))
                    .start_content(Some(NodeContent::List(vec![
                        NodeContent::new(|| {
                            top_nav_item()
                                .label("Overview")
                                .href(Some("#".into()))
                                .is_selected(true)
                        }),
                        NodeContent::new(|| {
                            top_nav_mega_menu()
                                .label("Products")
                                .items(Some(NodeContent::List(vec![
                                    NodeContent::new(|| {
                                        top_nav_mega_menu_item()
                                            .title("Deploy")
                                            .description(Some(
                                                "Ship to production in seconds".into(),
                                            ))
                                            .icon(Some(NodeContent::new(|| {
                                                icon("rocket").size(IconSize::Md)
                                            })))
                                            .href(Some("#deploy".into()))
                                    }),
                                    NodeContent::new(|| {
                                        top_nav_mega_menu_item()
                                            .title("Documentation")
                                            .description(Some(
                                                "Guides, references, and tutorials".into(),
                                            ))
                                            .icon(Some(NodeContent::new(|| {
                                                icon("book").size(IconSize::Md)
                                            })))
                                            .href(Some("#docs".into()))
                                    }),
                                    NodeContent::new(|| {
                                        top_nav_mega_menu_item()
                                            .title("API")
                                            .description(Some(
                                                "Programmatic access to all features".into(),
                                            ))
                                            .icon(Some(NodeContent::new(|| {
                                                icon("code").size(IconSize::Md)
                                            })))
                                            .href(Some("#api".into()))
                                    }),
                                    NodeContent::new(|| {
                                        top_nav_mega_menu_item()
                                            .title("Security")
                                            .description(Some("Enterprise-grade protection".into()))
                                            .icon(Some(NodeContent::new(|| {
                                                icon("shield").size(IconSize::Md)
                                            })))
                                            .href(Some("#security".into()))
                                    }),
                                ])))
                                .featured(Some(NodeContent::new(|| {
                                    top_nav_mega_menu_featured_card()
                                        .title("What's New")
                                        .description(Some(
                                            "Check out our latest features and improvements in the Q2 release."
                                                .into(),
                                        ))
                                        .link_label(Some("Read the changelog".into()))
                                        .link_href(Some("#changelog".into()))
                                })))
                        }),
                    ])))
                    .end_content(Some(NodeContent::new(|| icon("search").size(IconSize::Md)))),
            ),
    )
}
