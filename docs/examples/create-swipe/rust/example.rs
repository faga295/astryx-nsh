use astryx_nsh::{
    CallbackProp, CreateSwipeOptions, ItemSwipeActionVariant, ListItemKey, StackDirection,
    SwipeAction, SwipeActivateEvent, TextColor, card, create_swipe, list, list_item, stack,
    text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let result = signal(SharedString::from("No swipe action yet"));
    let archive = {
        let result = result;
        CallbackProp::sync(move |event: SwipeActivateEvent| {
            let key = match event.item_key {
                Some(ListItemKey::String(key)) => key.to_string(),
                Some(ListItemKey::Number(key)) => key.to_string(),
                None => "none".into(),
            };
            result.set(format!("{} for {key}", event.id).into());
        })
    };
    let delete = {
        let result = result;
        CallbackProp::sync(move |event: SwipeActivateEvent| {
            let key = match event.item_key {
                Some(ListItemKey::String(key)) => key.to_string(),
                Some(ListItemKey::Number(key)) => key.to_string(),
                None => "none".into(),
            };
            result.set(format!("{} for {key}", event.id).into());
        })
    };
    let mail_swipe = create_swipe(CreateSwipeOptions {
        leading: vec![SwipeAction {
            id: "archive".into(),
            label: "Archive".into(),
            icon: None,
            on_activate: archive.clone(),
            is_disabled: false,
            variant: ItemSwipeActionVariant::Accent,
            has_removal: false,
        }],
        trailing: vec![SwipeAction {
            id: "delete".into(),
            label: "Delete".into(),
            icon: None,
            on_activate: archive,
            is_disabled: false,
            variant: ItemSwipeActionVariant::Destructive,
            has_removal: true,
        }],
        swipe_behavior: Default::default(),
    });
    let commit_swipe = create_swipe(CreateSwipeOptions {
        leading: vec![],
        trailing: vec![SwipeAction {
            id: "remove".into(),
            label: "Remove".into(),
            icon: None,
            on_activate: delete,
            is_disabled: false,
            variant: ItemSwipeActionVariant::Destructive,
            has_removal: false,
        }],
        swipe_behavior: astryx_nsh::ItemSwipeBehavior::Commit,
    });

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(420.0)))
            .child(
                astryx_text(
                    "Swipe a row sideways. Reveal actions are tappable; a commit swipe fires its single trailing action.",
                )
                .color(Some(TextColor::Secondary)),
            )
            .child(
                card().padding(Some(astryx_nsh::SpacingStep::from(0.0))).child(
                    list()
                        .has_dividers(true)
                        .child(
                            list_item("Inbox")
                                .description("Drag sideways to reveal actions")
                                .item_key(ListItemKey::from("inbox"))
                                .swipe(mail_swipe.clone()),
                        )
                        .child(
                            list_item("Drafts")
                                .description("Reveal or commit actions by row")
                                .item_key(ListItemKey::from("drafts"))
                                .swipe(mail_swipe),
                        ),
                ),
            )
            .child(
                card().padding(Some(astryx_nsh::SpacingStep::from(0.0))).child(
                    list().has_dividers(true).child(
                        list_item("Notification")
                            .description("Full swipe removes")
                            .item_key(ListItemKey::from("notif"))
                            .swipe(commit_swipe),
                    ),
                ),
            )
            .child(astryx_text(move || format!("Result: {}", result.get()))),
    )
}
