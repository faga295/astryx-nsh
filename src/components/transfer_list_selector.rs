//! ComplexSelector-backed field opening a [`TransferList`] surface.
use super::{
    action_lifecycle::OptimisticAction,
    field::{effective_rtl, field_props, inline_row, local},
    transfer_list::{TransferListBusy, TransferListOption, TransferListReorderable},
};
use crate::{
    ButtonSize, ButtonVariant, CallbackProp, FieldSize, LayerPlacement, NodeContent,
    SyncCallbackProp, button, theme,
};
use nsh_core::{
    element::Settles,
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TransferListSelectorCommitBehavior {
    #[default]
    Immediate,
    Staged,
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
    /// Message shown when the selected list is empty.
    pub selected_empty_text: Prop<Option<SharedString>>,
    /// Message shown when every option has been selected.
    pub available_empty_text: Prop<Option<SharedString>>,
    /// Shown in a list while the search matches none of its options.
    pub empty_search_text: Prop<Option<SharedString>>,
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
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let _ = props.field();
    let owner = Owner::current();
    let open = signal(false);
    let draft = signal(props.value.get_untracked());
    let lifecycle = OptimisticAction::<Vec<SharedString>>::new();
    let applied = computed(move || lifecycle.value(|| props.value.get()));
    let busy = computed(move || props.is_loading.get() || lifecycle.is_pending());
    let is_staged = move || {
        props.commit_behavior.get() == TransferListSelectorCommitBehavior::Staged
    };
    let frozen = move || props.is_disabled.get();

    effect(move || {
        let value = props.value.get();
        if !open.get() {
            draft.set(value);
        }
    });
    effect(move || {
        if open.get() {
            draft.set(props.value.get());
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
        owner.run(|| {
            spawn(async move {
                let result = match handler {
                    Some(job) => job.await,
                    None => Ok(()),
                };
                if let Err(error) = result {
                    eprintln!("TransferListSelector onChange: {error}");
                    return;
                }
                if let Some(job) = action
                    && let Err(error) = lifecycle
                        .run_action(next.clone(), job.call(next.clone()))
                        .await
                {
                    eprintln!("TransferListSelector changeAction: {error}");
                }
            })
        });
    };

    let content = NodeContent::new(move || {
        let staged = is_staged();
        let shown = if staged { draft.get() } else { applied.get() };
        provide_context(TransferListBusy(Prop::bind(move || busy.get())));
        let mut surface = view()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .max_h(px(480.))
            .bg(theme::surface())
            .text_color(theme::portal_foreground())
            .rounded(theme::radius_container)
            .overflow_hidden();
        surface = surface.child(
            crate::transfer_list()
                .label(props.label)
                .is_label_hidden(true)
                .options(props.options)
                .is_disabled(props.is_disabled)
                .value(shown)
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
                .reorderable(props.reorderable)
                .has_select_all(props.has_select_all)
                .has_clear(props.has_clear)
                .selected_empty_text(props.selected_empty_text)
                .available_empty_text(props.available_empty_text)
                .empty_search_text(props.empty_search_text),
        );
        if staged {
            surface = surface.child(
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
                        .on_click(move || {
                            draft.set(props.value.get_untracked());
                            open.set(false);
                        }),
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
                            if value != props.value.get_untracked() {
                                commit(value);
                            }
                            open.set(false);
                        }),
                    ),
            );
        }
        surface
    });

    crate::complex_selector()
        .label(props.label)
        .description(props.description)
        .is_label_hidden(props.is_label_hidden)
        .is_optional(props.is_optional)
        .is_required(props.is_required)
        .is_disabled(props.is_disabled)
        .label_tooltip(props.label_tooltip)
        .width(props.width)
        .size(props.size)
        .placement(props.placement)
        .status(props.status)
        .status_variant(move || Some(props.status_variant.get()))
        .is_loading(move || busy.get())
        .trigger_label(move || {
            props.trigger_label.get().or_else(|| {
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
                draft.set(props.value.get_untracked());
            }
            open.set(next);
        })
        .content(Some(content))
}
