use astryx_nsh::{NodeContent, TopNavMenuItemData, top_nav, top_nav_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        top_nav().children(Some(NodeContent::new(|| {
            top_nav_menu().label("Products").items(vec![
                TopNavMenuItemData {
                    title: "Analytics".into(),
                    description: Some("Usage metrics and trends".into()),
                    icon: None,
                    href: Some("#".into()),
                    on_click: None,
                    has_close_on_select: None,
                },
                TopNavMenuItemData {
                    title: "Automation".into(),
                    description: Some("Workflows and rules".into()),
                    icon: None,
                    href: Some("#".into()),
                    on_click: None,
                    has_close_on_select: None,
                },
                TopNavMenuItemData {
                    title: "Billing".into(),
                    description: None,
                    icon: None,
                    href: Some("#".into()),
                    on_click: None,
                    has_close_on_select: None,
                },
            ])
        }))),
    )
}
