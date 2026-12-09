use super::layout::visible_items;
use crate::NodeContent;
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AspectRatioShape {
    #[default]
    Rectangle,
    Ellipse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum AspectRatioFit {
    Cover,
    Contain,
    Center,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct AspectRatioProps {
    /// Width divided by height (for example 16 / 9, 4 / 3, or 1).
    #[prop(default = 1.)]
    pub ratio: Prop<f32>,
    /// Clip container as a rectangle or an ellipse.
    #[prop(default)]
    pub shape: Prop<AspectRatioShape>,
    /// How to position and size the child inside the box.
    pub fit: Prop<Option<AspectRatioFit>>,
    /// Content displayed inside the ratio box.
    pub children: Prop<Option<NodeContent>>,
}

/// Maintain a fixed width-to-height ratio for media or placeholder content.
#[component]
pub fn AspectRatio(props: AspectRatioProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let measured_width = signal(0.0f32);
    let computed_height = computed(move || {
        let w = measured_width.get();
        let r = props.ratio.get();
        if w > 0. && r.is_finite() && r > 0. {
            Some(w / r)
        } else {
            None
        }
    });
    let host = cx.__host();
    view()
        .relative()
        .w_full()
        .min_h(px(0.))
        .flex_shrink_0()
        .overflow_hidden()
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0;
            if (w - measured_width.get_untracked()).abs() > 0.25 {
                measured_width.set(w);
            }
        })
        .style_with(move |mut s| {
            if let Some(h) = computed_height.get() {
                s = s.h(px(h));
            }
            if props.shape.get() == AspectRatioShape::Ellipse {
                s = s.rounded(px(9999.));
            }
            s
        })
        .child(
            view()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .size_full()
                .style_with(move |s| match props.fit.get() {
                    Some(AspectRatioFit::Center) => s.items_center().justify_center(),
                    Some(AspectRatioFit::Cover | AspectRatioFit::Contain) | None => s,
                })
                .child(dynamic(move || {
                    let Some(content) = props.children.get() else {
                        return Vec::new();
                    };
                    let mut items = Vec::new();
                    visible_items(&content, &mut items);
                    if props.fit.get() != Some(AspectRatioFit::Center)
                        && items.len() == 1
                        && matches!(items[0], NodeContent::Script(_))
                    {
                        return vec![
                            view()
                                .size_full()
                                .grid()
                                .grid_cols(1)
                                .grid_rows(1)
                                .child(items[0].render(host, "children"))
                                .into_element(),
                        ];
                    }
                    if items.len() == 1 {
                        return vec![items[0].render(host, "children")];
                    }
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| item.render(host, format!("children:{index}")))
                        .collect()
                })),
        )
}
