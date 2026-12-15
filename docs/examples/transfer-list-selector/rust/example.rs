use astryx_nsh::{
    SyncCallbackProp, TransferListOption, TransferListReorderMove, TransferListReorderable,
    TransferListSelectorCommitBehavior, text, transfer_list_selector, v_stack,
};
use nsh_core::prelude::*;

fn option(value: &str, label: &str, group: &str) -> TransferListOption {
    TransferListOption {
        value: value.to_owned().into(),
        label: label.to_owned().into(),
        group: Some(group.to_owned().into()),
        ..Default::default()
    }
}

pub fn scene() -> impl IntoElement {
    let value = signal(vec![
        SharedString::from("name"),
        SharedString::from("status"),
    ]);
    let reorderable =
        TransferListReorderable::new(SyncCallbackProp::new(move |mv: TransferListReorderMove| {
            let mut next: Vec<SharedString> = value
                .get_untracked()
                .into_iter()
                .filter(|item| item != &mv.key)
                .collect();
            let to = (mv.to as usize).min(next.len());
            next.insert(to, mv.key.clone());
            value.set(next);
        }))
        .is_reorderable(SyncCallbackProp::new(|item: SharedString| {
            item.as_ref() != "name"
        }));
    v_stack()
        .gap(12.0)
        .p(px(24.))
        .max_w(px(420.))
        .child(
            transfer_list_selector()
                .label("Visible fields")
                .description("Review field visibility, then apply or cancel.")
                .options(vec![
                    option("name", "Name", "Core"),
                    option("status", "Status", "Core"),
                    option("owner", "Owner", "People"),
                    option("team", "Team", "People"),
                ])
                .value(value)
                .on_change(Some(SyncCallbackProp::new(
                    move |next: Vec<SharedString>| value.set(next),
                )))
                .commit_behavior(TransferListSelectorCommitBehavior::Staged)
                .selected_label("Visible fields")
                .available_label("Available fields")
                .has_search(true)
                .has_select_all(true)
                .has_clear(true)
                .reorderable(Some(reorderable)),
        )
        .child(text(move || value.get().join(", ")))
}
