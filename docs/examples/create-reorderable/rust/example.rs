use astryx_nsh::{
    ReorderHandleOptions, ReorderKey, ReorderMove, ReorderPlacement, ReorderRevealBehavior,
    ReorderableOptions, StackDirection, SyncCallbackProp, button, card, create_reorderable, stack,
    text as astryx_text,
};
use nsh_core::prelude::*;

fn key(name: &str) -> ReorderKey {
    ReorderKey::from(name)
}

pub fn scene() -> impl IntoElement {
    let order = signal(vec![key("alpha"), key("beta"), key("gamma"), key("delta")]);
    let status = signal(SharedString::from("Ready"));
    let last_move = signal(SharedString::from("No move committed"));
    let order_cb = order;
    let last_move_cb = last_move;
    let reorderable = create_reorderable(ReorderableOptions {
        keys: Some(vec![key("alpha"), key("beta"), key("gamma"), key("delta")]),
        on_reorder: SyncCallbackProp::sync(move |mv: ReorderMove| {
            let mut next = order_cb.get_untracked();
            next.retain(|item| item != &mv.key);
            let to = mv.to.max(0) as usize;
            let to = to.min(next.len());
            next.insert(to, mv.key.clone());
            order_cb.set(next);
            last_move_cb.set(format!("{} → position {}", mv.key, to + 1).into());
        }),
        is_reorderable: Some(SyncCallbackProp::sync(|k: ReorderKey| {
            k != ReorderKey::from("alpha")
        })),
        handle: Some(ReorderHandleOptions {
            placement: Some(ReorderPlacement::End),
            reveal_behavior: Some(ReorderRevealBehavior::Always),
        }),
    });

    let start_beta = {
        let r = reorderable.clone();
        let status = status;
        move || {
            r.start_key("beta");
            status.set(r.status());
        }
    };
    let start_alpha = {
        let r = reorderable.clone();
        let status = status;
        move || {
            r.start_key("alpha");
            status.set(r.status());
        }
    };
    let move_down = {
        let r = reorderable.clone();
        let status = status;
        move || {
            r.move_down();
            status.set(r.status());
        }
    };
    let move_up = {
        let r = reorderable.clone();
        let status = status;
        move || {
            r.move_up();
            status.set(r.status());
        }
    };
    let done = {
        let r = reorderable.clone();
        let status = status;
        move || {
            r.end();
            status.set(r.status());
        }
    };

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(420.0)))
            .child(astryx_text(
                "Use the buttons to start keyboard or pointer reorder mode. The first row is pinned and cannot move.",
            ))
            .child(
                card().padding(Some(astryx_nsh::SpacingStep::from(4.0))).child(
                    astryx_text(move || {
                        order
                            .get()
                            .iter()
                            .enumerate()
                            .map(|(i, k)| format!("{}. {k}", i + 1))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    }),
                ),
            )
            .child(astryx_text(move || format!("Last move: {}", last_move.get())))
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .wrap(astryx_nsh::StackWrap::Wrap)
                    .child(button("Reorder beta").on_click(start_beta))
                    .child(button("Reorder alpha").on_click(start_alpha))
                    .child(button("Move up").on_click(move_up))
                    .child(button("Move down").on_click(move_down))
                    .child(button("Done").on_click(done)),
            )
            .child(astryx_text(move || format!("Status: {}", status.get()))),
    )
}
