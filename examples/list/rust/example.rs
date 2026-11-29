use astryx_nsh::{
    CallbackProp, CreateSwipeOptions, ItemSwipeActionVariant, ListDensity, ListEdge, ListItemKey,
    ListStyle, NodeContent, SwipeAction, SwipeActivateEvent, create_swipe, list, list_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let current = signal("Overview");
    let opens = signal(0_u32);
    let swipe_status = signal("No swipe action".to_owned());
    let draft_swipe = create_swipe(CreateSwipeOptions {
        trailing: vec![SwipeAction {
            id: "archive".into(),
            label: "Archive".into(),
            icon: None,
            on_activate: CallbackProp::sync(move |event: SwipeActivateEvent| {
                swipe_status.set(format!("{}:draft", event.id))
            }),
            is_disabled: false,
            variant: ItemSwipeActionVariant::Accent,
            has_removal: false,
        }],
        ..CreateSwipeOptions::default()
    });
    let open = move |name| {
        current.set(name);
        opens.update(|count| *count += 1);
    };

    view()
        .gap(px(16.))
        .child(
            list()
                .header("Workspace")
                .has_dividers(true)
                .child(
                    list_item("Overview")
                        .description("Activity and recent files")
                        .is_selected(move || current.get() == "Overview")
                        .on_click(CallbackProp::sync(move |()| open("Overview"))),
                )
                .child(
                    list_item("Members")
                        .is_disabled(true)
                        .on_click(CallbackProp::sync(move |()| open("Members"))),
                )
                .child(
                    list_item("Reports")
                        .href("/reports")
                        .end_content(NodeContent::element(text("New")))
                        .is_selected(move || current.get() == "Reports")
                        .on_click(CallbackProp::sync(move |()| open("Reports"))),
                ),
        )
        .child(
            list()
                .header("Setup steps")
                .density(ListDensity::Compact)
                .edge(ListEdge::Flush)
                .list_style(ListStyle::Decimal)
                .start(2)
                .child(list_item("Choose a workspace"))
                .child(list_item("Invite teammates")),
        )
        .child(text(move || {
            format!("Opened: {} ({})", current.get(), opens.get())
        }))
        .child(
            list().header("Swipe actions").child(
                list_item("Draft proposal")
                    .description("Swipe to reveal Archive")
                    .item_key(ListItemKey::from("draft"))
                    .swipe(draft_swipe),
            ),
        )
        .child(text(move || swipe_status.get()))
}
