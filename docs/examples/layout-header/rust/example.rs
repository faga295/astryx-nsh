use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, CodeBlockLength, LayoutHeight, NodeContent,
    SpacingStep, StackCrossAlignment, StackMainAlignment, TextColor, TextType, badge, button,
    h_stack, heading, layout, layout_content, layout_header, section, text as astryx_text,
    v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let has_divider = signal(true);

    view().p(px(24.0)).child(
        section()
            .padding(Some(SpacingStep::from(4.0)))
            .height(Some(CodeBlockLength::Points(240.0)))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .header(Some(NodeContent::new(move || {
                        layout_header()
                            .has_divider(move || Some(has_divider.get()))
                            .padding(Some(SpacingStep::from(3.0)))
                            .padding_block_end(Some(SpacingStep::from(3.0)))
                            .label("Workspace header")
                            .children(Some(NodeContent::new(move || {
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .h_align(Some(StackMainAlignment::Between))
                                    .child(
                                        h_stack()
                                            .gap(2.0)
                                            .v_align(Some(StackCrossAlignment::Center))
                                            .child(heading(4, "Deployments"))
                                            .child(
                                                badge()
                                                    .variant(BadgeVariant::Success)
                                                    .label("Healthy"),
                                            ),
                                    )
                                    .child(
                                        button(move || {
                                            if has_divider.get() {
                                                "Hide divider"
                                            } else {
                                                "Show divider"
                                            }
                                        })
                                        .size(Some(ButtonSize::Sm))
                                        .variant(ButtonVariant::Secondary)
                                        .on_click(move || {
                                            has_divider.set(!has_divider.get_untracked())
                                        }),
                                    )
                            })))
                    })))
                    .content(Some(NodeContent::new(move || {
                        layout_content().children(Some(NodeContent::new(move || {
                            v_stack()
                                .gap(2.0)
                                .child(heading(5, "Pinned header region"))
                                .child(
                                    astryx_text(move || {
                                        if has_divider.get() {
                                            "LayoutHeader draws a bottom divider separating controls from scrolling content."
                                        } else {
                                            "The bottom divider is hidden while custom header padding stays intact."
                                        }
                                    })
                                    .text_type(TextType::Body)
                                    .color(TextColor::Secondary),
                                )
                        })))
                    })))
            }))),
    )
}
