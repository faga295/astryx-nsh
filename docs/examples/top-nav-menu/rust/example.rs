use astryx_nsh::{NodeContent, TopNavMenuItemData, top_nav, top_nav_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    top_nav().children(Some(NodeContent::new(|| {
        top_nav_menu().label("Resources").items(vec![
            TopNavMenuItemData {
                title: "Documentation".into(),
                description: Some("Guides and API references".into()),
                icon: None,
                href: None,
                on_click: None,
                has_close_on_select: Some(true),
            },
            TopNavMenuItemData {
                title: "Changelog".into(),
                description: Some("Release history".into()),
                icon: None,
                href: None,
                on_click: None,
                has_close_on_select: Some(true),
            },
        ])
    })))
}
