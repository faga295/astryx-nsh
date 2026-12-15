//! ComplexSelector-backed field opening a [`TransferList`] surface.
use super::{
    action_lifecycle::OptimisticAction,
    field::{effective_rtl, field_props, inline_row, local},
    transfer_list::{TransferListBusy, TransferListOption, TransferListReorderable, TransferListReorderMove},
};
use crate::{
    ButtonSize, ButtonVariant, CallbackProp, ContentRenderer, FieldSize, LayerPlacement, NodeContent,
    SyncCallbackProp, button, theme,
};
use nsh_core::{element::Settles, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TransferListSelectorCommitBehavior {
    #[default]
    Immediate,
    Staged,
}

fn move_value(value: &[SharedString], key: &SharedString, to: usize) -> Vec<SharedString> {
    let mut next: Vec<SharedString> = value.iter().filter(|item| *item != key).cloned().collect();
    let at = to.min(next.len());
    next.insert(at, key.clone());
    next
}

field_props!(TransferListSelectorProps {
    /// Content shown in the closed selector trigger.
    pub trigger_label: Prop<Option<NodeContent>>,
    /// Complete option pool.
    pub options: Prop<Vec<TransferListOption>>,
    /// Ordered values applied outside the selector.
    pub value: Prop<Vec<SharedString>>,
    /// Called when a value is committed.
    pub on_change: Prop<Option<SyncCallbackProp<Vec<SharedString>>>>,
    /// Optional async action after a changed value is applied.
    pub change_action: Prop<Option<CallbackProp<Vec<SharedString>, Settles>>>,
    /// Controls when changes are committed.
    #[prop(default)]
    pub commit_behavior: Prop<TransferListSelectorCommitBehavior>,
    /// Label for the staged commit action.
    pub apply_label: Prop<Option<SharedString>>,
    /// Label for the staged discard action.
    pub cancel_label: Prop<Option<SharedString>>,
    /// Heading and accessible name for the selected list.
    pub selected_label: Prop<Option<SharedString>>,
    /// Heading and accessible name for the available list.
    pub available_label: Prop<Option<SharedString>>,
    /// Shows a shared search field that filters both lists.
    #[prop(default)]
    pub has_search: Prop<bool>,
    /// Accessible label for the shared search field.
    pub search_label: Prop<Option<SharedString>>,
    /// Placeholder shown in the shared search field.
    pub search_placeholder: Prop<Option<SharedString>>,
    /// Makes the selected options reorderable.
    pub reorderable: Prop<Option<TransferListReorderable>>,
    /// Shows Add all for transfer-enabled available options.
    #[prop(default)]
    pub has_select_all: Prop<bool>,
    /// Shows Clear for transfer-enabled selected options.
    #[prop(default)]
    pub has_clear: Prop<bool>,
    /// Customizes row content without changing built-in actions.
    pub render_option: Prop<Option<ContentRenderer<TransferListOption>>>,
    /// Message shown when the selected list is empty.
    pub selected_empty_text: Prop<Option<SharedString>>,
    /// Message shown when every option has been selected.
    pub available_empty_text: Prop<Option<SharedString>>,
    /// Shown in a list while the search matches none of its options.
    pub empty_search_text: Prop<Option<NodeContent>>,
    /// Show loading state on the trigger and disable transfer interaction while busy.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Trigger and field size.
    #[prop(default)]
    pub size: Prop<FieldSize>,
    /// Popover placement relative to the trigger.
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
});

/// A transfer-list field that opens in a selector popover.
#[component]
pub fn TransferListSelector(
    props: TransferListSelectorProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let _ = props.field();
    let host = cx.__host();
    let owner = Owner::current();
    let initial = props.value.get_untracked();
    let open = signal(false);
    let draft = signal(initial.clone());
    let lifecycle = OptimisticAction::<Vec<SharedString>>::new();
    let applied = computed(move || lifecycle.value(|| props.value.get()));
    let busy = computed(move || props.is_loading.get() || lifecycle.is_pending());
    let is_staged = move || {
        props.commit_behavior.get() == TransferListSelectorCommitBehavior::Staged
    };
    let frozen = move || props.is_disabled.get();

    // Reset the draft only when the applied value or commit behavior changes.
    let source = stored(Some((
        initial,
        props.commit_behavior.get_untracked(),
    )));
    effect(move || {
        let value = applied.get();
        let behavior = props.commit_behavior.get();
        let previous = source.replace(Some((value.clone(), behavior)));
        let changed = previous
            .as_ref()
            .is_none_or(|(old_value, old_behavior)| {
                old_value != &value || *old_behavior != behavior
            });
        if changed {
            draft.set(value);
        }
    });

    let commit = move |next: Vec<SharedString>| {
        if frozen() {
            return;
        }
        let handler = props
            .on_change
            .get_untracked()
            .map(|callback| callback.call(next.clone()));
        let action = props.change_action.get_untracked();
        let job = action.map(|callback| callback.call(next.clone()));
        let has_action = job.is_some();
        if has_action {
            lifecycle.begin_action(next.clone());
        }
        owner.run(|| {
            spawn(async move {
                if let Some(handler) = handler
                    && let Err(error) = handler.await
                {
                    eprintln!("TransferListSelector onChange: {error}");
                    if has_action {
                        lifecycle.end_action();
                    }
                    return;
                }
                if let Some(job) = job
                    && let Err(error) = job.await
                {
                    eprintln!("TransferListSelector changeAction: {error}");
                }
                if has_action {
                    lifecycle.end_action();
                }
            })
        });
    };
    let cancel = move || {
        draft.set(applied.get_untracked());
        open.set(false);
    };
    let staged_reorder = SyncCallbackProp::new(move |mv: TransferListReorderMove| {
        let current = draft.get_untracked();
        draft.set(move_value(&current, &mv.key, mv.to as usize));
    });
    let reorderable = Prop::bind(move || {
        let owner_reorderable = props.reorderable.get()?;
        if is_staged() {
            Some(TransferListReorderable {
                on_reorder: Some(staged_reorder.clone()),
                is_reorderable: owner_reorderable.is_reorderable,
            })
        } else {
            Some(owner_reorderable)
        }
    });

    let forwarded_empty_search = Prop::bind(move || {
        props
            .empty_search_text
            .get()
            .map(|content| content.with_host(host))
    });
    let forwarded_render_option = Prop::bind(move || {
        props.render_option.get().map(|render| {
            ContentRenderer::new(move |option: &TransferListOption| {
                render.render(
                    host,
                    format!("selector-row:{}", option.value),
                    option.clone(),
                )
            })
        })
    });
    let content = NodeContent::new(move || {
        provide_context(TransferListBusy(Prop::bind(move || busy.get())));
        let list = crate::transfer_list()
            .label(props.label)
            .is_label_hidden(true)
            .options(props.options)
            .is_disabled(props.is_disabled)
            .value(Prop::bind(move || {
                if is_staged() {
                    draft.get()
                } else {
                    applied.get()
                }
            }))
            .on_change(Some(SyncCallbackProp::new(
                move |next: Vec<SharedString>| {
                    if is_staged() {
                        draft.set(next);
                    } else {
                        commit(next);
                    }
                },
            )))
            .selected_label(props.selected_label)
            .available_label(props.available_label)
            .has_search(props.has_search)
            .search_label(props.search_label)
            .search_placeholder(props.search_placeholder)
            .reorderable(reorderable)
            .has_select_all(props.has_select_all)
            .has_clear(props.has_clear)
            .render_option(forwarded_render_option)
            .selected_empty_text(props.selected_empty_text)
            .available_empty_text(props.available_empty_text)
            .empty_search_text(forwarded_empty_search);
        let footer = when(
            move || is_staged(),
            move || {
                view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .p(px(12.))
                    .border_t_1()
                    .border_color(theme::border)
                    .bg(theme::surface())
                    .child(
                        button(move || {
                            props
                                .cancel_label
                                .get()
                                .unwrap_or_else(|| local("Cancel", "取消").into())
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || cancel()),
                    )
                    .child(
                        button(move || {
                            props
                                .apply_label
                                .get()
                                .unwrap_or_else(|| local("Apply", "应用").into())
                        })
                        .variant(ButtonVariant::Primary)
                        .size(ButtonSize::Sm)
                        .is_disabled(move || props.is_disabled.get() || busy.get())
                        .is_loading(move || busy.get())
                        .on_click(move || {
                            let value = draft.get_untracked();
                            if value != applied.get_untracked() {
                                commit(value);
                            }
                            open.set(false);
                        }),
                    )
            },
        );
        view()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .max_h(px(480.))
            .bg(theme::surface())
            .text_color(theme::portal_foreground())
            .rounded(theme::radius_container)
            .overflow_hidden()
            .child(list)
            .child(footer)
    });

    let forwarded_trigger = NodeContent::forward_opt(props.trigger_label, host);
    crate::complex_selector()
        .label(props.label)
        .description(props.description)
        .is_label_hidden(props.is_label_hidden)
        .is_optional(props.is_optional)
        .is_required(props.is_required)
        .is_disabled(props.is_disabled)
        .label_tooltip(props.label_tooltip)
        .width(Prop::bind(move || {
            Some(props.width.get().unwrap_or_else(|| {
                let cap = (window().width.0 - 32.0).clamp(240.0, 656.0);
                px(cap).into()
            }))
        }))
        .size(props.size)
        .placement(props.placement)
        .status(props.status)
        .status_variant(move || Some(props.status_variant.get()))
        .is_loading(move || busy.get())
        .trigger_label(move || {
            forwarded_trigger().or_else(|| {
                Some(NodeContent::from(format!(
                    "{} {}",
                    applied.get().len(),
                    local("selected", "已选择")
                )))
            })
        })
        .is_open_controlled(move || Some(open.get()))
        .on_open_change(move |next: &bool| {
            let next = *next;
            if next == open.get_untracked() {
                return;
            }
            if next || is_staged() {
                draft.set(applied.get_untracked());
            }
            open.set(next);
        })
        .content(Some(content))
}
