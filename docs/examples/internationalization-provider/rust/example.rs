use astryx_nsh::{
    ButtonSize, SelectorItem, SelectorOptionData, StackAlignment, StackDirection, SyncCallbackProp,
    internationalization_provider, segmented_control, segmented_control_item, selector, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let locale = signal(SharedString::new_static("en"));
    let value = signal(None::<SharedString>);
    view().p(px(24.)).child(
        internationalization_provider().locale(locale).child(
            stack()
                .direction(StackDirection::Vertical)
                .gap(4.0)
                .h_align(Some(StackAlignment::Center))
                .child(
                    segmented_control()
                        .label("Language")
                        .value(locale)
                        .size(ButtonSize::Sm)
                        .on_change(move |next: &SharedString| locale.set(next.clone()))
                        .child(segmented_control_item().value("en").label("EN"))
                        .child(segmented_control_item().value("zh-CN").label("中文"))
                        .child(segmented_control_item().value("fr").label("FR")),
                )
                .child(
                    selector("Billing region")
                        .width(DefiniteLength::from(px(300.)))
                        .options(vec![
                            SelectorItem::Option(SelectorOptionData {
                                value: "americas".into(),
                                label: Some("Americas".into()),
                                ..Default::default()
                            }),
                            SelectorItem::Option(SelectorOptionData {
                                value: "emea".into(),
                                label: Some("EMEA".into()),
                                ..Default::default()
                            }),
                            SelectorItem::Option(SelectorOptionData {
                                value: "apac".into(),
                                label: Some("APAC".into()),
                                ..Default::default()
                            }),
                        ])
                        .value(value)
                        .on_change(Some(SyncCallbackProp::new(move |next| value.set(next))))
                        .has_clear(true),
                ),
        ),
    )
}
