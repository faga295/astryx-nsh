use astryx_nsh::{
    ButtonSize, ButtonVariant, ContentRenderer, NodeContent, OverflowItem, SpacingStep,
    ToastOptions, alert_dialog, button, overflow_list, theme, toast_viewport, use_toast,
};
use nsh_core::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct DestructiveAction {
    action: &'static str,
    verb: &'static str,
    done: &'static str,
}

const ACTIONS: &[&str] = &["Edit", "Duplicate", "Share", "Archive", "Delete"];

fn destructive(action: &str) -> Option<DestructiveAction> {
    match action {
        "Archive" => Some(DestructiveAction {
            action: "Archive",
            verb: "archive",
            done: "archived",
        }),
        "Delete" => Some(DestructiveAction {
            action: "Delete",
            verb: "delete",
            done: "deleted",
        }),
        _ => None,
    }
}

#[component]
fn OverflowListDemo() -> impl IntoElement {
    let show_toast = use_toast();
    let pending = signal(None::<DestructiveAction>);

    view().p(px(24.0)).child(
        view()
            .max_w(px(400.0))
            .border_1()
            .border_color(theme::border)
            .p(px(8.0))
            .child(
                overflow_list()
                    .gap(SpacingStep::from(2.0))
                    .overflow_renderer(Some(ContentRenderer::new(
                        move |overflow_items: &Vec<OverflowItem>| {
                            let count = overflow_items.len();
                            let noun = if count == 1 { "action" } else { "actions" };
                            button(SharedString::from(format!("+{count} more")))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move || {
                                    let _ = show_toast.show(ToastOptions::new(format!(
                                        "Demo: the {count} hidden {noun} would show here"
                                    )));
                                })
                        },
                    )))
                    .children(NodeContent::List(
                        ACTIONS
                            .iter()
                            .map(|&action| {
                                NodeContent::new(move || {
                                    button(action).size(ButtonSize::Sm).on_click(move || {
                                        if let Some(target) = destructive(action) {
                                            pending.set(Some(target));
                                        } else {
                                            let _ = show_toast.show(ToastOptions::new(format!(
                                                "Demo: {action} would run here"
                                            )));
                                        }
                                    })
                                })
                            })
                            .collect(),
                    )),
            )
            .child(
                alert_dialog()
                    .is_open(move || pending.get().is_some())
                    .title(move || {
                        pending
                            .get()
                            .map(|item| SharedString::from(format!("{} this item?", item.action)))
                            .unwrap_or_default()
                    })
                    .description(move || {
                        pending
                            .get()
                            .map(|item| {
                                SharedString::from(format!(
                                    "This demo won't {} anything.",
                                    item.verb
                                ))
                            })
                            .unwrap_or_default()
                    })
                    .action_label(move || {
                        pending
                            .get()
                            .map(|item| SharedString::from(item.action))
                            .unwrap_or_default()
                    })
                    .on_open_change(move |next: &bool| {
                        if !*next {
                            pending.set(None);
                        }
                    })
                    .on_action(move || {
                        if let Some(item) = pending.get_untracked() {
                            pending.set(None);
                            let _ = show_toast.show(ToastOptions::new(format!(
                                "Demo: the item would be {} here",
                                item.done
                            )));
                        }
                    }),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(overflow_list_demo())
}
