use super::{
    chat::visible, list::ListContainerPadding, scrollable_area::use_container_padding,
    theme_variant::theme_variant,
};
use crate::{NodeContent, theme};
use nsh_core::{geometry::Axis, prelude::*};

theme_variant!(
    DividerVariant,
    DividerVariantMap,
    Subtle,
    Subtle = "subtle",
    Strong = "strong"
);

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DividerProps {
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    pub label: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub variant: Prop<DividerVariant>,
    #[prop(default)]
    pub is_full_bleed: Prop<bool>,
}

/// Divide the available space around an optional label on either axis.
#[component]
pub fn Divider(props: DividerProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let inline = use_context::<ListContainerPadding>();
    let padding = use_container_padding();
    let horizontal = move || props.orientation.get() == Axis::Horizontal;
    let line = move || {
        view()
            .flex_1()
            .style_with(move |style| {
                if horizontal() {
                    style.h(px(1.))
                } else {
                    style.w(px(1.))
                }
            })
            .bg(move || match props.variant.get() {
                DividerVariant::Subtle => theme::adaptive(
                    "astryx-border-subtle",
                    AdaptiveColor::new(
                        rgb(0).opacity(20. / 255.),
                        rgb(0xffffff).opacity(26. / 255.),
                    ),
                ),
                DividerVariant::Strong => {
                    theme::adaptive("astryx-border-emphasized", theme::border())
                }
                DividerVariant::Custom(name) => {
                    theme::adaptive(&format!("astryx-divider-{name}"), theme::border())
                }
            })
            .accessibility_elements_hidden(true)
    };
    let label_ref = element_ref();
    let label_text = computed(move || {
        props
            .label
            .get()
            .filter(visible)
            .map(|label| label.plain_text())
            .filter(|s| !s.trim().is_empty())
            .map(SharedString::from)
    });
    view()
        .items_center()
        .self_stretch()
        .accessible(true)
        .accessibility_orientation(move || Some(props.orientation.get()))
        .optional_label(label_text)
        .accessibility_described_by(move || {
            if props.label.get().as_ref().is_some_and(visible) {
                Some(label_ref)
            } else {
                None
            }
        })
        .style_with(move |style| {
            if horizontal() {
                let style = style.flex_row();
                if let Some(p) = inline.filter(|_| props.is_full_bleed.get()) {
                    return style.ms(-p.inline(true)).me(-p.inline(false));
                }
                style
            } else {
                let style = style.flex_col();
                if let Some(p) = padding.filter(|_| props.is_full_bleed.get()) {
                    // Omit `h(relative(1.))` when full-bleed so flex cross-axis
                    // stretching expands the divider across the negative block
                    // margins (`100% + block_start + block_end`) edge-to-edge.
                    return style.mt(-p.block_start.get()).mb(-p.block_end.get());
                }
                style.h(relative(1.))
            }
        })
        .child(line())
        .child(dynamic(move || {
            props.label.get().filter(visible).map(|label| {
                view()
                    .element_ref(&label_ref)
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(theme::secondary_foreground)
                    .style_with(move |s| {
                        if horizontal() {
                            s.px(px(12.))
                        } else {
                            s.py(px(12.))
                        }
                    })
                    .child(label.render(cx.__host(), "label"))
            })
        }))
        .child(when(
            move || props.label.get().as_ref().is_some_and(visible),
            line,
        ))
}
