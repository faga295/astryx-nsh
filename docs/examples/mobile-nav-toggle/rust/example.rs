use astryx_nsh::{
    AppShellBreakpoint, AppShellMobileNav, ButtonClickHandler, MobileNavConfig, NodeContent,
    SpacingStep, StackCrossAlignment, TextType, app_shell, h_stack, heading, mobile_nav,
    mobile_nav_toggle, side_nav_item, side_nav_section, top_nav, top_nav_heading, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Overview");
    let toggle_count = signal(0_u32);

    let drawer_item = move |label: &'static str, icon_name: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).h(px(300.)).child(
        app_shell()
            .content_padding(SpacingStep::from(4.))
            .top_nav(Some(NodeContent::new(move || {
                top_nav()
                    .label(Some("Mobile header".into()))
                    .heading(Some(NodeContent::new(move || {
                        h_stack()
                            .gap(2.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(
                                mobile_nav_toggle()
                                    .label(Some("Toggle workspace menu".into()))
                                    .on_click(Some(ButtonClickHandler::new(move |_| {
                                        toggle_count.update(|n| *n += 1);
                                    }))),
                            )
                            .child(top_nav_heading().heading(Some("Workspace".into())))
                    })))
            })))
            .mobile_nav(Some(AppShellMobileNav::Config(MobileNavConfig {
                breakpoint: AppShellBreakpoint::TwoXl,
                default_is_mobile: true,
                has_toggle: Some(false),
                content: Some(NodeContent::new(move || {
                    mobile_nav()
                        .header(Some(NodeContent::from("Workspace")))
                        .children(NodeContent::new(move || {
                            side_nav_section()
                                .title("Navigation")
                                .children(NodeContent::List(vec![
                                    NodeContent::new(move || drawer_item("Overview", "home")),
                                    NodeContent::new(move || drawer_item("Projects", "box")),
                                    NodeContent::new(move || drawer_item("Reports", "chart")),
                                ]))
                        }))
                })),
                ..Default::default()
            })))
            .child(
                v_stack()
                    .gap(SpacingStep::from(2.))
                    .child(heading(3, move || NodeContent::from(selected.get())))
                    .child(
                        astryx_nsh::text(move || {
                            SharedString::from(format!(
                                "Activate the menu button to open the navigation drawer (toggled {}).",
                                toggle_count.get()
                            ))
                        })
                        .text_type(TextType::Supporting),
                    ),
            ),
    )
}
