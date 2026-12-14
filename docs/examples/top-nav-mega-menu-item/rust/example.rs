use astryx_nsh::{
    IconSize, NodeContent, SpacingStep, SyncCallbackProp, TextType, icon, stack, top_nav,
    top_nav_heading, top_nav_mega_menu, top_nav_mega_menu_item, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("None yet");

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .child(
                stack()
                    .width(DefiniteLength::from(px(600.)))
                    .max_width(DefiniteLength::from(relative(1.)))
                    .child(
                        top_nav()
                            .label(Some("Product menu".into()))
                            .heading(Some(NodeContent::new(|| {
                                top_nav_heading().heading(Some("Platform".into()))
                            })))
                            .start_content(Some(NodeContent::new(move || {
                                top_nav_mega_menu()
                                    .label("Capabilities")
                                    .items(Some(NodeContent::List(vec![
                                        NodeContent::new(move || {
                                            top_nav_mega_menu_item()
                                                .title("Deploy")
                                                .description(Some(
                                                    "Ship builds to production".into(),
                                                ))
                                                .icon(Some(NodeContent::new(|| {
                                                    icon("rocket").size(IconSize::Md)
                                                })))
                                                .on_click(Some(SyncCallbackProp::new(move |()| {
                                                    selected.set("Deploy");
                                                })))
                                        }),
                                        NodeContent::new(move || {
                                            top_nav_mega_menu_item()
                                                .title("API Explorer")
                                                .description(Some(
                                                    "Inspect endpoints without closing the menu"
                                                        .into(),
                                                ))
                                                .icon(Some(NodeContent::new(|| {
                                                    icon("code").size(IconSize::Md)
                                                })))
                                                .has_close_on_select(false)
                                                .on_click(Some(SyncCallbackProp::new(move |()| {
                                                    selected.set("API Explorer");
                                                })))
                                        }),
                                        NodeContent::new(move || {
                                            top_nav_mega_menu_item()
                                                .title("Security")
                                                .description(Some(
                                                    "Policies, audit logs, and SSO".into(),
                                                ))
                                                .icon(Some(NodeContent::new(|| {
                                                    icon("shield").size(IconSize::Md)
                                                })))
                                                .on_click(Some(SyncCallbackProp::new(move |()| {
                                                    selected.set("Security");
                                                })))
                                        }),
                                        NodeContent::new(|| {
                                            top_nav_mega_menu_item()
                                                .title("Documentation")
                                                .description(Some("Open reference guides".into()))
                                                .icon(Some(NodeContent::new(|| {
                                                    icon("book").size(IconSize::Md)
                                                })))
                                                .href(Some("#docs".into()))
                                        }),
                                    ])))
                            }))),
                    ),
            )
            .child(
                astryx_nsh::text(move || {
                    SharedString::from(format!("Last activated item: {}", selected.get()))
                })
                .text_type(TextType::Supporting),
            ),
    )
}
