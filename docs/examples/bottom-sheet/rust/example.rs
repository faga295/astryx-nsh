use astryx_nsh::{
    CheckboxValue, NodeContent, SpacingStep, SyncCallbackProp, bottom_sheet, button, checkbox_list,
    checkbox_list_item, divider, heading, section, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_open = signal(false);
    let in_stock = signal(false);
    let on_sale = signal(false);
    let free_shipping = signal(false);

    view()
        .p(px(24.))
        .child(button("Open sheet").on_click(move || is_open.set(true)))
        .child(
            bottom_sheet()
                .is_open(is_open)
                .label("Filters")
                .on_open_change(move |next: &bool| is_open.set(*next))
                .child(section().padding(4.0).children(Some(NodeContent::new(
                    move || {
                        v_stack()
                            .gap(SpacingStep::from(4.))
                            .child(heading(3, "Filters"))
                            .child(divider())
                            .child(
                                checkbox_list()
                                    .label("Filters")
                                    .is_label_hidden(true)
                                    .child(
                                        checkbox_list_item()
                                            .label(NodeContent::from("In stock"))
                                            .is_checked(move || {
                                                Some(CheckboxValue::from(in_stock.get()))
                                            })
                                            .on_check(Some(SyncCallbackProp::new(
                                                move |next: bool| in_stock.set(next),
                                            ))),
                                    )
                                    .child(
                                        checkbox_list_item()
                                            .label(NodeContent::from("On sale"))
                                            .is_checked(move || {
                                                Some(CheckboxValue::from(on_sale.get()))
                                            })
                                            .on_check(Some(SyncCallbackProp::new(
                                                move |next: bool| on_sale.set(next),
                                            ))),
                                    )
                                    .child(
                                        checkbox_list_item()
                                            .label(NodeContent::from("Free shipping"))
                                            .is_checked(move || {
                                                Some(CheckboxValue::from(free_shipping.get()))
                                            })
                                            .on_check(Some(SyncCallbackProp::new(
                                                move |next: bool| free_shipping.set(next),
                                            ))),
                                    ),
                            )
                            .child(button("Apply").on_click(move || is_open.set(false)))
                    },
                )))),
        )
}
