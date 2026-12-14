use astryx_nsh::{
    IconSize, NodeContent, TextColor, TextType, icon, segmented_control, segmented_control_item,
    text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mode = signal(SharedString::new_static("grid"));
    let compact_mode = signal(SharedString::new_static("grid"));

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                v_stack()
                    .gap(1.0)
                    .child(
                        astryx_text("Labeled segments with icons and a disabled item")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        segmented_control()
                            .label("Layout mode")
                            .value(mode)
                            .on_change(move |next: &SharedString| mode.set(next.clone()))
                            .child(
                                segmented_control_item()
                                    .value("grid")
                                    .label("Grid")
                                    .icon(Some(NodeContent::new(|| icon("grid").size(IconSize::Sm)))),
                            )
                            .child(
                                segmented_control_item()
                                    .value("document")
                                    .label("List")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("document").size(IconSize::Sm)
                                    }))),
                            )
                            .child(
                                segmented_control_item()
                                    .value("chart")
                                    .label("Chart")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("chart").size(IconSize::Sm)
                                    }))),
                            )
                            .child(
                                segmented_control_item()
                                    .value("archive")
                                    .label("Archive")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("archive").size(IconSize::Sm)
                                    })))
                                    .is_disabled(true),
                            ),
                    ),
            )
            .child(
                v_stack()
                    .gap(1.0)
                    .child(
                        astryx_text("Icon-only segments using isLabelHidden (tooltip preserves label)")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        segmented_control()
                            .label("Compact layout mode")
                            .value(compact_mode)
                            .on_change(move |next: &SharedString| compact_mode.set(next.clone()))
                            .child(
                                segmented_control_item()
                                    .value("grid")
                                    .label("Grid view")
                                    .icon(Some(NodeContent::new(|| icon("grid").size(IconSize::Sm))))
                                    .is_label_hidden(true),
                            )
                            .child(
                                segmented_control_item()
                                    .value("document")
                                    .label("List view")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("document").size(IconSize::Sm)
                                    })))
                                    .is_label_hidden(true),
                            )
                            .child(
                                segmented_control_item()
                                    .value("chart")
                                    .label("Chart view")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("chart").size(IconSize::Sm)
                                    })))
                                    .is_label_hidden(true),
                            ),
                    ),
            ),
    )
}
