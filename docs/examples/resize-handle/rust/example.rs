use astryx_nsh::{
    CardVariant, CodeBlockLength, LayoutHeight, NodeContent, TextColor, card, heading, layout,
    layout_content, layout_panel, resize_handle, text as astryx_text, v_stack,
};
use nsh_core::{geometry::Axis, prelude::*};

pub fn scene() -> impl IntoElement {
    let width = signal(200.0_f32);
    let card_width = signal(600.0_f32);

    view().p(px(24.0)).child(
        view()
            .w(px(600.0))
            .max_w(relative(1.0))
            .on_layout(move |bounds: &Bounds<Points>| {
                if bounds.size.width.0 > 0.0 {
                    card_width.set(bounds.size.width.0);
                }
            })
            .child(
                card()
                    .variant(CardVariant::Muted)
                    .height(Some(CodeBlockLength::Points(280.0)))
                    .width(Some(CodeBlockLength::Points(600.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        layout()
                            .height(LayoutHeight::Fill)
                            .start(Some(NodeContent::List(vec![
                                NodeContent::new(move || {
                                    layout_panel()
                                        .width(move || Some(CodeBlockLength::Points(width.get())))
                                        .has_divider(false)
                                        .children(Some(NodeContent::new(move || {
                                            v_stack()
                                                .gap(2.0)
                                                .child(heading(4, "Sidebar"))
                                                .child(
                                                    astryx_text(move || {
                                                        format!(
                                                            "{}px wide",
                                                            width.get().round() as i32
                                                        )
                                                    })
                                                    .color(TextColor::Secondary),
                                                )
                                        })))
                                }),
                                NodeContent::new(move || {
                                    resize_handle("Resize sidebar")
                                        .direction(Some(Axis::Horizontal))
                                        .has_divider(true)
                                        .size(width)
                                        .min_size(120.0)
                                        .max_size(move || (card_width.get() * 0.66).round())
                                        .on_resize(move |next: &f32| width.set(*next))
                                }),
                            ])))
                            .content(Some(NodeContent::new(|| {
                                layout_content().children(Some(NodeContent::new(|| {
                                    v_stack()
                                        .gap(2.0)
                                        .child(heading(4, "Content"))
                                        .child(
                                            astryx_text("Drag the handle to resize the sidebar.")
                                                .color(TextColor::Secondary),
                                        )
                                })))
                            })))
                    }))),
            ),
    )
}
