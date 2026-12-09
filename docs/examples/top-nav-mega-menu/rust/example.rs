use astryx_nsh::{NodeContent, top_nav, top_nav_mega_menu, top_nav_mega_menu_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        top_nav().children(Some(NodeContent::new(|| {
            top_nav_mega_menu()
                .label("Products")
                .items(Some(NodeContent::List(vec![
                    NodeContent::new(|| {
                        top_nav_mega_menu_item()
                            .title("Analytics")
                            .description(Some("Usage metrics".into()))
                            .href(Some("#".into()))
                    }),
                    NodeContent::new(|| {
                        top_nav_mega_menu_item()
                            .title("Automation")
                            .description(Some("Workflows".into()))
                            .href(Some("#".into()))
                    }),
                ])))
        }))),
    )
}
