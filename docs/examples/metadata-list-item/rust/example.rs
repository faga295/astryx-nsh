use astryx_nsh::{
    BadgeVariant, CodeBlockLength, IconSize, MetadataColumns, MetadataLabel,
    MetadataLabelPosition, NodeContent, StackDirection, badge, card, icon, metadata_list,
    metadata_list_item, segmented_control, segmented_control_item, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let position_key = signal(SharedString::new_static("start"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Label position")
                    .value(position_key)
                    .on_change(move |next: &SharedString| position_key.set(next.clone()))
                    .child(segmented_control_item().value("start").label("Start"))
                    .child(segmented_control_item().value("top").label("Top")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(460.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        metadata_list()
                            .columns(MetadataColumns::Single)
                            .accessibility_label(Some(SharedString::from("Release metadata")))
                            .label(move || {
                                let pos = if position_key.get().as_ref() == "top" {
                                    MetadataLabelPosition::Top
                                } else {
                                    MetadataLabelPosition::Start
                                };
                                Some(MetadataLabel {
                                    position: Some(pos),
                                    width: Some(CodeBlockLength::Points(120.0)),
                                })
                            })
                            .children(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    metadata_list_item()
                                        .label("Service")
                                        .icon(Some(NodeContent::new(|| {
                                            icon("code").size(IconSize::Sm)
                                        })))
                                        .children("checkout-api")
                                }),
                                NodeContent::new(|| {
                                    metadata_list_item()
                                        .label("Status")
                                        .icon(Some(NodeContent::new(|| {
                                            icon("check").size(IconSize::Sm)
                                        })))
                                        .children(NodeContent::new(|| {
                                            badge().label("Healthy").variant(BadgeVariant::Success)
                                        }))
                                }),
                                NodeContent::new(|| {
                                    metadata_list_item()
                                        .label("Owner")
                                        .icon(Some(NodeContent::new(|| {
                                            icon("user").size(IconSize::Sm)
                                        })))
                                        .children("Ana Thomas")
                                }),
                                NodeContent::new(|| {
                                    metadata_list_item()
                                        .label("Updated")
                                        .icon(Some(NodeContent::new(|| {
                                            icon("clock").size(IconSize::Sm)
                                        })))
                                        .children("2 minutes ago")
                                }),
                            ]))
                    }))),
            ),
    )
}
