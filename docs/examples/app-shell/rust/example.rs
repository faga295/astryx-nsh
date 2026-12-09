use astryx_nsh::{
    AppShellVariant, ButtonClickHandler, NodeContent, SpacingStep, TextColor, TextType, app_shell,
    heading, side_nav, side_nav_item, top_nav, top_nav_heading, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let page = signal("Dashboard");

    let nav_item = move |label: &'static str| {
        side_nav_item()
            .label(label)
            .is_selected(move || page.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| page.set(label))))
    };

    view().h(px(320.)).w_full().child(
        app_shell()
            .variant(AppShellVariant::Surface)
            .content_padding(SpacingStep::from(4.))
            .top_nav(Some(NodeContent::new(|| {
                top_nav()
                    .label(Some("Navigation".into()))
                    .heading(Some(NodeContent::new(|| {
                        top_nav_heading().heading(Some("My App".into()))
                    })))
            })))
            .side_nav(Some(NodeContent::new(move || {
                side_nav().children(NodeContent::new(move || {
                    view()
                        .child(nav_item("Dashboard"))
                        .child(nav_item("Settings"))
                        .child(nav_item("Help"))
                }))
            })))
            .child(
                v_stack()
                    .gap(SpacingStep::from(3.))
                    .child(heading(2, move || NodeContent::from(page.get())))
                    .child(
                        astryx_nsh::text(
                            "Welcome back. Here is an overview of your workspace.",
                        )
                        .text_type(TextType::Body)
                        .color(Some(TextColor::Secondary)),
                    ),
            ),
    )
}
