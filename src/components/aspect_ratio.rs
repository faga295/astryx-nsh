use crate::NodeContent;
use nsh_core::{ResizeMode, prelude::*};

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
            let r = props.ratio.get();
            if r.is_finite() && r > 0. {
                s = s.aspect_ratio(r);
            }
            if let Some(h) = computed_height.get() {
                s = s.h(px(h));
            }
            if props.shape.get() == AspectRatioShape::Ellipse {
                // nsh-core 0.9.0 borderRadius only accepts scalar Points (not percentage 50%);
                // 9999px is the closest supported full-pill/circle clip without panicking.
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
                    Some(AspectRatioFit::Cover) => s
                        .grid()
                        .grid_template_columns("minmax(0, 1fr)")
                        .grid_template_rows("minmax(0, 1fr)")
                        .object_fit(ResizeMode::Cover),
                    Some(AspectRatioFit::Contain) => s
                        .grid()
                        .grid_template_columns("minmax(0, 1fr)")
                        .grid_template_rows("minmax(0, 1fr)")
                        .object_fit(ResizeMode::Contain),
                    None => s,
                })
                .child(dynamic(move || {
                    props
                        .children
                        .get()
                        .map(|content| content.render(host, "children"))
                })),
        )
}
