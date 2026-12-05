use astryx_nsh::{BreadcrumbMenu, DropdownMenuOption, breadcrumb_item, breadcrumbs};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        breadcrumbs()
            .child(breadcrumb_item().href("/").children("Home"))
            .child(
                breadcrumb_item()
                    .menu(Some(BreadcrumbMenu::Items(vec![DropdownMenuOption {
                        label: "Open projects".into(),
                        ..Default::default()
                    }])))
                    .children("Projects"),
            )
            .child(breadcrumb_item().is_current(true).children("Editor")),
    )
}
