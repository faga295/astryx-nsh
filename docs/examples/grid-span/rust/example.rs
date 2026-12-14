use astryx_nsh::{
    CardVariant, CodeBlockLength, GridColumns, GridSpanColumns, NodeContent, SpacingStep,
    TextColor, TextType, card, grid, grid_span, heading, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        grid()
            .columns(GridColumns::Fixed(3))
            .gap(SpacingStep::from(2.0))
            .width(Some(CodeBlockLength::Points(440.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .child(
                grid_span()
                    .columns(Some(GridSpanColumns::Full))
                    .children(Some(NodeContent::new(|| {
                        card()
                            .variant(CardVariant::Muted)
                            .children(Some(NodeContent::new(|| {
                                v_stack().gap(1.0).child(heading(4, "Full-width banner")).child(
                                    astryx_text("columns=\"full\"")
                                        .text_type(TextType::Supporting)
                                        .color(TextColor::Secondary),
                                )
                            })))
                    }))),
            )
            .child(
                grid_span()
                    .rows(Some(2))
                    .children(Some(NodeContent::new(|| {
                        card()
                            .height(Some(CodeBlockLength::Css("100%".into())))
                            .children(Some(NodeContent::new(|| {
                                v_stack().gap(1.0).child(heading(5, "Tall tile")).child(
                                    astryx_text("rows=2")
                                        .text_type(TextType::Supporting)
                                        .color(TextColor::Secondary),
                                )
                            })))
                    }))),
            )
            .child(
                grid_span()
                    .columns(Some(GridSpanColumns::Count(2)))
                    .children(Some(NodeContent::new(|| {
                        card().children(Some(NodeContent::new(|| {
                            v_stack().gap(1.0).child(heading(5, "Wide tile")).child(
                                astryx_text("columns=2")
                                    .text_type(TextType::Supporting)
                                    .color(TextColor::Secondary),
                            )
                        })))
                    }))),
            )
            .child(card().children(Some(NodeContent::new(|| {
                astryx_text("Cell 1").text_type(TextType::Body)
            }))))
            .child(card().children(Some(NodeContent::new(|| {
                astryx_text("Cell 2").text_type(TextType::Body)
            })))),
    )
}
