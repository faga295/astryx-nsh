use astryx_nsh::{
    InputStatus, ListInputChange, ListInputColumn, ListInputItem, ListInputReorder,
    ListInputReorderable, SyncCallbackProp, list_input, text,
};
use nsh_core::prelude::*;

fn guest(id: &str, name: &str, email: &str) -> ListInputItem {
    ListInputItem::new(id, [name, email])
}

pub fn scene() -> impl IntoElement {
    let value = signal(vec![
        guest("guest-1", "Ada Lovelace", "ada@example.com"),
        guest("guest-2", "Grace Hopper", "grace@example.com"),
    ]);
    let next_id = stored(3_u64);
    let last_change = signal(SharedString::from("No changes yet"));

    let on_change = SyncCallbackProp::new({
        let last_change = last_change;
        move |(next, change): (Vec<ListInputItem>, ListInputChange)| {
            value.set(next);
            last_change.set(
                match change.change_type {
                    astryx_nsh::ListInputChangeType::Add => format!("Added {}", change.item.id),
                    astryx_nsh::ListInputChangeType::Remove => {
                        format!("Removed {}", change.item.id)
                    }
                    astryx_nsh::ListInputChangeType::Update => format!(
                        "Updated {}.{}",
                        change.item.id,
                        change.column_key.unwrap_or_default()
                    ),
                }
                .into(),
            );
        }
    });

    let create_item = SyncCallbackProp::new({
        let next_id = next_id;
        move |()| {
            let id = next_id.with(|next| {
                let value = *next;
                *next += 1;
                value
            });
            ListInputItem::new(
                format!("guest-{id}"),
                [String::new(), String::new()],
            )
        }
    });

    let reorderable = ListInputReorderable::new(SyncCallbackProp::new({
        let value = value;
        let last_change = last_change;
        move |movement: ListInputReorder| {
            let current = value.get_untracked();
            let Some(index) = current
                .iter()
                .position(|item| item.id == movement.key)
            else {
                return;
            };
            let moved = current[index].clone();
            let mut next: Vec<_> = current
                .into_iter()
                .filter(|item| item.id != movement.key)
                .collect();
            let to = (movement.to as usize).min(next.len());
            next.insert(to, moved);
            value.set(next);
            last_change.set(format!("Moved to position {}", to + 1).into());
        }
    }));

    let get_item_status = SyncCallbackProp::new(
        move |(guest, _index): (ListInputItem, u32)| {
            if guest
                .fields
                .first()
                .is_none_or(|name| name.trim().is_empty())
            {
                Some(InputStatus {
                    r#type: astryx_nsh::InputStatusType::Error,
                    message: Some("Name is required.".into()),
                })
            } else {
                None
            }
        },
    );

    let has_blank_name = move || {
        value
            .get()
            .iter()
            .any(|item| item.fields.first().is_none_or(|name| name.trim().is_empty()))
    };

    view().p(px(24.)).child(
        view()
            .w_full()
            .max_w(px(620.))
            .gap(px(12.))
            .child(
                list_input()
                    .label("Guests")
                    .description("Add the people who should receive an invitation.")
                    .item_name("guest")
                    .value(value)
                    .columns(vec![
                        ListInputColumn::new("name", "Name"),
                        ListInputColumn::new("email", "Email"),
                    ])
                    .max_items(Some(4))
                    .status(move || {
                        has_blank_name().then(|| InputStatus {
                            r#type: astryx_nsh::InputStatusType::Error,
                            message: Some("Every guest needs a name.".into()),
                        })
                    })
                    .get_item_status(Some(get_item_status))
                    .on_change(Some(on_change))
                    .create_item(Some(create_item))
                    .reorderable(Some(reorderable)),
            )
            .child(text(move || {
                format!(
                    "Count: {} · {}",
                    value.get().len(),
                    last_change.get()
                )
            })),
    )
}
