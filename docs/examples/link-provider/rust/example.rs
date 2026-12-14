use astryx_nsh::{
    BadgeVariant, ContentRenderer, LinkComponentType, LinkDestination, LinkRenderProps,
    NodeContent, StackCrossAlignment, TextColor, TextType, badge, h_stack, link, link_provider,
    text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let current_route = signal(SharedString::new_static("/overview"));
    let router = LinkComponentType::Custom(ContentRenderer::new(move |props: &LinkRenderProps| {
        let destination = match props.to.as_ref().or(props.href.as_ref()) {
            Some(LinkDestination::Path(path)) => path.clone(),
            _ => SharedString::new_static("/"),
        };
        let on_click = props.on_click.clone();
        let next_route = destination.clone();
        link(props.children.clone())
            .link_as(Some(LinkComponentType::Anchor))
            .href(Some(LinkDestination::Path(destination)))
            .has_underline(props.has_underline)
            .is_standalone(props.is_standalone)
            .on_click(move |event| {
                event.prevent_default();
                if let Some(handler) = &on_click {
                    handler.call(event);
                }
                current_route.set(next_route.clone());
            })
    }));

    view().p(px(24.0)).child(
        link_provider().component(router).child(
            v_stack()
                .gap(3.0)
                .child(
                    h_stack()
                        .gap(2.0)
                        .align(StackCrossAlignment::Center)
                        .child(
                            astryx_text("Active route:")
                                .text_type(TextType::Supporting)
                                .color(Some(TextColor::Secondary)),
                        )
                        .child(
                            badge()
                                .label(move || NodeContent::from(current_route.get()))
                                .variant(BadgeVariant::Info),
                        ),
                )
                .child(
                    h_stack()
                        .gap(4.0)
                        .align(StackCrossAlignment::Center)
                        .child(
                            link(NodeContent::from("Overview"))
                                .href("/overview")
                                .is_standalone(true),
                        )
                        .child(
                            link(NodeContent::from("Settings"))
                                .href("/settings")
                                .is_standalone(true),
                        )
                        .child(
                            link(NodeContent::from("Billing"))
                                .href("/billing")
                                .is_standalone(true),
                        )
                        .child(
                            link(NodeContent::from("External (as=\"a\")"))
                                .link_as(Some(LinkComponentType::Anchor))
                                .href("https://example.com")
                                .is_standalone(true)
                                .is_external_link(true)
                                .on_click(|e| e.prevent_default()),
                        ),
                ),
        ),
    )
}
