use astryx_nsh::{
    ButtonSize, ButtonVariant, CodeBlockLength, LayoutHeight, NodeContent, SpacingStep,
    StackCrossAlignment, StackMainAlignment, TextColor, TextType, button, card, h_stack, heading,
    layout, layout_content, layout_header, section, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

const ENTRIES: [&str; 6] = [
    "Deployed build #412 to staging",
    "Merged PR #184: layout region tokens",
    "Updated dark mode contrast checks",
    "Published Astryx NSH docs preview",
    "Verified keyboard focus restoration",
    "Archived completed sprint milestones",
];

pub fn scene() -> impl IntoElement {
    let scrollable = signal(true);

    view().p(px(24.0)).child(
        section()
            .padding(Some(SpacingStep::from(4.0)))
            .height(Some(CodeBlockLength::Points(280.0)))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .header(Some(NodeContent::new(move || {
                        layout_header().has_divider(Some(true)).children(Some(
                            NodeContent::new(move || {
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .h_align(Some(StackMainAlignment::Between))
                                    .child(heading(4, "Activity log"))
                                    .child(
                                        button(move || {
                                            if scrollable.get() {
                                                "Scroll: On"
                                            } else {
                                                "Scroll: Off"
                                            }
                                        })
                                        .size(Some(ButtonSize::Sm))
                                        .variant(ButtonVariant::Secondary)
                                        .on_click(move || {
                                            scrollable.set(!scrollable.get_untracked())
                                        }),
                                    )
                            }),
                        ))
                    })))
                    .content(Some(NodeContent::new(move || {
                        layout_content()
                            .padding(Some(SpacingStep::from(4.0)))
                            .is_scrollable(scrollable)
                            .label("Activity feed")
                            .children(Some(NodeContent::new(|| {
                                let mut stack = v_stack().gap(2.0);
                                for (index, entry) in ENTRIES.iter().enumerate() {
                                    let title = format!("Event {}", index + 1);
                                    let detail = *entry;
                                    stack = stack.child(
                                        card().padding(Some(SpacingStep::from(3.0))).children(
                                            Some(NodeContent::new(move || {
                                                v_stack()
                                                    .gap(1.0)
                                                    .child(
                                                        astryx_text(title.clone())
                                                            .text_type(TextType::Label),
                                                    )
                                                    .child(
                                                        astryx_text(detail)
                                                            .text_type(TextType::Body)
                                                            .color(TextColor::Secondary),
                                                    )
                                            })),
                                        ),
                                    );
                                }
                                stack
                            })))
                    })))
            }))),
    )
}
