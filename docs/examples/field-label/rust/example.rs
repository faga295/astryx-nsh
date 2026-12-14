use astryx_nsh::{NodeContent, StackDirection, field_label, stack, theme};
use nsh_core::{element::input, prelude::*};

pub fn scene() -> impl IntoElement {
    let slug = signal(String::from("astryx-docs"));
    let slug_input = element_ref();

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(340.0)))
            .child(
                view()
                    .child(
                        field_label()
                            .label("Workspace slug")
                            .input_id("workspace-slug")
                            .label_id("workspace-slug-label")
                            .description(Some(NodeContent::from(
                                "Lowercase letters, numbers, and hyphens.",
                            )))
                            .description_id("workspace-slug-desc")
                            .label_icon(Some(NodeContent::from("search")))
                            .label_tooltip("Appears in your workspace URL path.")
                            .is_required(true)
                            .on_label_press(move |_: &SharedString| slug_input.focus()),
                    )
                    .child(
                        input()
                            .element_ref(&slug_input)
                            .native_id("workspace-slug")
                            .label("Workspace slug")
                            .accessibility_description(
                                "Lowercase letters, numbers, and hyphens.",
                            )
                            .h(px(32.0))
                            .px(px(12.0))
                            .border(px(1.0))
                            .border_color(theme::border)
                            .text_color(theme::foreground)
                            .rounded(px(8.0))
                            .value(slug)
                            .on_change(move |next: &str| slug.set(next.to_owned())),
                    ),
            )
            .child(
                field_label()
                    .label("Custom domain")
                    .input_id("custom-domain")
                    .description(Some(NodeContent::from(
                        "Can be configured later in workspace settings.",
                    )))
                    .is_optional(true),
            )
            .child(
                field_label()
                    .label("Archived permissions")
                    .input_id("archived-permissions")
                    .description(Some(NodeContent::from(
                        "Group label in disabled presentation.",
                    )))
                    .is_group_label(true)
                    .is_disabled(true),
            ),
    )
}
