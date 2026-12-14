use astryx_nsh::{
    BadgeVariant, ContentRenderer, NodeContent, SelectorItem, SelectorOptionData,
    SelectorOptionLayout, SpacingStep, SyncCallbackProp, TextColor, TextType, badge, card,
    selector, selector_option, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Some(SharedString::new_static("production")));
    let options = vec![
        SelectorItem::Option(SelectorOptionData {
            value: "production".into(),
            label: Some("Production".into()),
            description: Some(NodeContent::from("us-east-1 · live traffic")),
            icon: Some(NodeContent::from("rocket")),
            ..Default::default()
        }),
        SelectorItem::Option(SelectorOptionData {
            value: "staging".into(),
            label: Some("Staging".into()),
            description: Some(NodeContent::from("eu-west-1 · release verification")),
            icon: Some(NodeContent::from("shield")),
            ..Default::default()
        }),
        SelectorItem::Option(SelectorOptionData {
            value: "sandbox".into(),
            label: Some("Sandbox".into()),
            description: Some(NodeContent::from("local · isolated test data")),
            icon: Some(NodeContent::from("wrench")),
            ..Default::default()
        }),
    ];

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .width(DefiniteLength::from(px(340.0)))
            .child(
                selector("Deploy target")
                    .width(Some(DefiniteLength::from(px(340.0))))
                    .options(options)
                    .value(value)
                    .on_change(Some(SyncCallbackProp::new(move |next| value.set(next))))
                    .render_option(Some(ContentRenderer::new(|option: &SelectorOptionData| {
                        let is_live = option.value.as_ref() == "production";
                        selector_option()
                            .label(NodeContent::from(
                                option
                                    .label
                                    .clone()
                                    .unwrap_or_else(|| option.value.clone()),
                            ))
                            .description(option.description.clone())
                            .icon(option.icon.clone())
                            .layout(SelectorOptionLayout::Stacked)
                            .end_content(is_live.then(|| {
                                NodeContent::new(|| {
                                    badge()
                                        .label(NodeContent::from("Live"))
                                        .variant(BadgeVariant::Success)
                                })
                            }))
                    })))
                    .render_value(Some(ContentRenderer::new(|option: &SelectorOptionData| {
                        selector_option()
                            .label(NodeContent::from(
                                option
                                    .label
                                    .clone()
                                    .unwrap_or_else(|| option.value.clone()),
                            ))
                            .description(option.description.clone())
                            .icon(option.icon.clone())
                            .layout(SelectorOptionLayout::Inline)
                    }))),
            )
            .child(
                card()
                    .padding(Some(SpacingStep::from(3.0)))
                    .children(Some(NodeContent::new(|| {
                        v_stack()
                            .gap(3.0)
                            .child(
                                astryx_text("Direct layout comparison (stacked vs inline)")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            )
                            .child(
                                selector_option()
                                    .label(NodeContent::from("Stacked layout"))
                                    .description(Some(NodeContent::from(
                                        "Description sits on its own line",
                                    )))
                                    .icon(Some(NodeContent::from("rocket")))
                                    .layout(SelectorOptionLayout::Stacked)
                                    .end_content(Some(NodeContent::new(|| {
                                        badge()
                                            .label(NodeContent::from("Default"))
                                            .variant(BadgeVariant::Neutral)
                                    }))),
                            )
                            .child(
                                selector_option()
                                    .label(NodeContent::from("Inline layout"))
                                    .description(Some(NodeContent::from(
                                        "Fits compact single-line triggers",
                                    )))
                                    .icon(Some(NodeContent::from("shield")))
                                    .layout(SelectorOptionLayout::Inline),
                            )
                    }))),
            ),
    )
}
