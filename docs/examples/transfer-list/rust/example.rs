use astryx_nsh::{
    SyncCallbackProp, TransferListOption, TransferListReorderMove, TransferListReorderable,
    text, transfer_list, v_stack,
};
use nsh_core::prelude::*;

fn option(value: &str, label: &str, group: Option<&str>) -> TransferListOption {
    TransferListOption {
        value: value.to_owned().into(),
        label: label.to_owned().into(),
        group: group.map(|group| group.to_owned().into()),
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
        .max_w(px(720.))
        .child(
            transfer_list()
                .label("Visible columns")
                .description("Move columns between available and selected, and reorder selected rows.")
                .options(vec![
                    option("name", "Name", Some("Core")),
                    option("status", "Status", Some("Core")),
                    option("owner", "Owner", Some("People")),
                    option("team", "Team", Some("People")),
                    option("priority", "Priority", Some("Core")),
                ])
                .value(value)
                .on_change(Some(SyncCallbackProp::new(
                    move |next: Vec<SharedString>| value.set(next),
                )))
                .selected_label("Visible columns")
                .available_label("Available columns")
                .has_search(true)
                .has_select_all(true)
                .has_clear(true)
                .reorderable(Some(reorderable)),
        )
        .child(text(move || value.get().join(", ")))
}
