use crate::{NodeContent, SearchableItem, theme};
use nsh_core::{LineHeight, prelude::*};
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TypeaheadItemProps {
    pub item: Prop<SearchableItem>,
    pub icon: Prop<Option<NodeContent>>,
    pub description: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Group labels are supplied by the search source.
    pub group: Prop<Option<SharedString>>,
}
/// Render suggestion content without taking focus from its combobox.
#[component]
pub fn TypeaheadItem(props: TypeaheadItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        if let Some(custom) = props.item.get().element {
            return custom.render(cx.__host(), "element");
        }
        view()
            .style_with(move |s| super::field::inline_row(s, super::field::effective_rtl()))
            .items_center()
            .gap(px(8.))
            .min_h(px(0.))
            .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
            .child(when(
                move || props.icon.get().is_some(),
                move || {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .child(super::chat::slot(props.icon, cx.__host(), "icon"))
                },
            ))
            .child(
                view()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        text(move || props.item.get().label)
                            .text_size(px(14.))
                            .line_height(LineHeight::Points(px(20.)))
                            .text_color(theme::foreground)
                            .truncate(),
                    )
                    .child(when(
                        move || props.description.get().is_some(),
                        move || {
                            text(move || props.description.get().unwrap_or_default())
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(16.)))
                                .text_color(theme::secondary_foreground)
                                .truncate()
                        },
                    )),
            )
            .into_element()
    })
}
