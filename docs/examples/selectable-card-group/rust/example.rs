use astryx_nsh::{
    NodeContent, SelectableCardGroupOrientation, SelectableCardGroupType, SelectableCardGroupValue,
    StackDirection, TextColor, TextType, heading, selectable_card, selectable_card_group, stack,
    text,
};
use nsh_core::prelude::*;

fn card(label: &'static str, value: &'static str, heading_text: &'static str, price: &'static str) -> impl IntoElement {
    selectable_card()
        .label(label)
        .value(Some(SharedString::from(value)))
        .width(Some(astryx_nsh::CodeBlockLength::Points(180.0)))
        .children(Some(NodeContent::element(
            stack()
                .direction(StackDirection::Vertical)
                .gap(1.0)
                .child(heading(4, heading_text))
                .child(
                    text(price)
                        .text_type(TextType::Supporting)
                        .color(Some(TextColor::Secondary)),
                ),
        )))
}

pub fn scene() -> impl IntoElement {
    let plan = signal(SelectableCardGroupValue::from("pro"));
    let appearance = signal(SelectableCardGroupValue::Single(None));
    let add_ons = signal(SelectableCardGroupValue::from(vec!["backups"]));

    view().p(px(16.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(640.0)))
            .child(
                selectable_card_group()
                    .label("Plan")
                    .value(plan)
                    .on_change(move |next: &SelectableCardGroupValue| plan.set(next.clone()))
                    .child(card("Basic", "basic", "Basic", "$9 / month"))
                    .child(card("Pro", "pro", "Pro", "$19 / month"))
                    .child(card("Team", "team", "Team", "$49 / month")),
            )
            .child(
                selectable_card_group()
                    .label("Appearance")
                    .selection_type(SelectableCardGroupType::SingleClearable)
                    .value(appearance)
                    .on_change(move |next: &SelectableCardGroupValue| {
                        appearance.set(next.clone())
                    })
                    .child(
                        selectable_card()
                            .label("Light")
                            .value(Some(SharedString::from("light")))
                            .children(Some(NodeContent::from("Light appearance"))),
                    )
                    .child(
                        selectable_card()
                            .label("Dark")
                            .value(Some(SharedString::from("dark")))
                            .children(Some(NodeContent::from("Dark appearance"))),
                    ),
            )
            .child(
                selectable_card_group()
                    .label("Add-ons")
                    .selection_type(SelectableCardGroupType::Multiple)
                    .value(add_ons)
                    .on_change(move |next: &SelectableCardGroupValue| add_ons.set(next.clone()))
                    .child(
                        selectable_card()
                            .label("Extra storage")
                            .value(Some(SharedString::from("storage")))
                            .children(Some(NodeContent::from("100 GB more space"))),
                    )
                    .child(
                        selectable_card()
                            .label("Priority support")
                            .value(Some(SharedString::from("support")))
                            .children(Some(NodeContent::from("Replies within an hour"))),
                    )
                    .child(
                        selectable_card()
                            .label("Daily backups")
                            .value(Some(SharedString::from("backups")))
                            .children(Some(NodeContent::from("Kept for 30 days"))),
                    ),
            ),
    )
}
