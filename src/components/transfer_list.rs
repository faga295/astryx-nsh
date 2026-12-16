//! Dual-list transfer picker with immediate value commits and optional reordering.
use super::{
    field::{effective_rtl, inline_row, local},
    icon::IconSize,
    interaction::{self, DisabledTabStop, InteractiveChromeOptions},
};
use crate::{
    ContentRenderer, NodeContent, SyncCallbackProp, text, theme,
};
use nsh_core::{
    AccessibilityState, LineHeight, WebElement, element::announce_for_accessibility, prelude::*,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};
use std::future::Future;

fn owner_call<F>(owner: Owner, done: F, label: &'static str)
where
    F: Future<Output = Result<(), String>> + 'static,
{
    owner.run(|| {
        spawn(async move {
            if let Err(error) = done.await {
                eprintln!("{label}: {error}");
            }
        });
    });
}

fn add_icon() -> NodeContent {
    NodeContent::new(|| {
        let markup = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"##;
        svg(nsh_core::element::ImageSrc::svg_markup(markup))
            .size(relative(1.))
            .accessibility_elements_hidden(true)
    })
}

fn action_icon(name: &'static str, size: IconSize) -> NodeContent {
    NodeContent::new(move || crate::icon(name).size(size).color(crate::IconColor::Inherit))
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TransferListOption {
    /// Stable value written to the controlled value array.
    pub value: SharedString,
    /// Visible option name and the basis of action labels.
    pub label: SharedString,
    /// Optional searchable metadata. Not rendered in the default row.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Optional group heading on the available side.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Prevents moving the option between the selected and available lists.
    #[prop(default)]
    pub is_transfer_disabled: bool,
    /// Explains why a transfer is unavailable.
    #[prop(skip_none)]
    pub disabled_message: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TransferListReorderMove {
    /// The value that moved.
    pub key: SharedString,
    /// Its index in the value array after the move.
    pub to: u32,
}

/// Callbacks that make selected options reorderable.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TransferListReorderable {
    /// Receives each move in value terms.
    #[prop(skip_none)]
    pub on_reorder: Option<SyncCallbackProp<TransferListReorderMove>>,
    /// Decides which values may move; other values keep their place.
    #[prop(skip_none)]
    pub is_reorderable: Option<SyncCallbackProp<SharedString, bool>>,
}

impl TransferListReorderable {
    pub fn new(on_reorder: SyncCallbackProp<TransferListReorderMove>) -> Self {
        Self {
            on_reorder: Some(on_reorder),
            is_reorderable: None,
        }
    }

    pub fn is_reorderable(mut self, is_reorderable: SyncCallbackProp<SharedString, bool>) -> Self {
        self.is_reorderable = Some(is_reorderable);
        self
    }

    fn reorder(&self, owner: Owner, key: SharedString, to: usize) {
        if let Some(callback) = &self.on_reorder {
            let done = callback.call(TransferListReorderMove {
                key,
                to: to as u32,
            });
            owner_call(owner, done, "TransferList onReorder");
        }
    }
}

/// Busy state supplied by a containing [`TransferListSelector`].
#[derive(Clone, Copy)]
pub(super) struct TransferListBusy(pub Prop<bool>);

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TransferListProps {
    /// Accessible name for the complete transfer control.
    pub label: Prop<SharedString>,
    /// Visually hides the control label while retaining its accessible name.
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    /// Supporting guidance shown below the control label.
    pub description: Prop<Option<SharedString>>,
    /// Complete option catalog.
    pub options: Prop<Vec<TransferListOption>>,
    /// Disables every transfer, reorder, Clear, Add all and search control.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Selected option values in display order.
    pub value: Prop<Vec<SharedString>>,
    /// Called immediately after a permitted option is added, removed, or bulk changed.
    pub on_change: Prop<Option<SyncCallbackProp<Vec<SharedString>>>>,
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
}

fn matches_query(option: &TransferListOption, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    option.label.to_lowercase().contains(query)
        || option
            .description
            .as_deref()
            .is_some_and(|description| description.to_lowercase().contains(query))
        || option
            .group
            .as_deref()
            .is_some_and(|group| group.to_lowercase().contains(query))
}

fn reordered_values(
    value: &[SharedString],
    shown: &[SharedString],
    key: &SharedString,
    to_index: usize,
) -> Vec<SharedString> {
    let mut order: Vec<SharedString> = shown
        .iter()
        .filter(|item| *item != key)
        .cloned()
        .collect();
    let at = to_index.min(order.len());
    order.insert(at, key.clone());
    let shown_set: HashSet<SharedString> = shown.iter().cloned().collect();
    let mut index = 0;
    value
        .iter()
        .map(|item| {
            if shown_set.contains(item) {
                let next = order[index].clone();
                index += 1;
                next
            } else {
                item.clone()
            }
        })
        .collect()
}

#[derive(Clone)]
enum TransferAnnouncement {
    Added(SharedString),
    Removed(SharedString),
    BulkAdded,
    BulkRemoved,
}

fn items_word(count: usize) -> &'static str {
    if local("en", "zh") == "zh" {
        "个项目"
    } else if count == 1 {
        "item"
    } else {
        "items"
    }
}

fn transfer_announcement(kind: TransferAnnouncement, count: usize) -> String {
    let zh = local("en", "zh") == "zh";
    match kind {
        TransferAnnouncement::Added(label) => {
            if zh {
                format!("已添加 {label}。已选择 {count} 个项目。")
            } else {
                format!("{label} added. {count} {} selected.", items_word(count))
            }
        }
        TransferAnnouncement::Removed(label) => {
            if zh {
                format!("已移除 {label}。已选择 {count} 个项目。")
            } else {
                format!("{label} removed. {count} {} selected.", items_word(count))
            }
        }
        TransferAnnouncement::BulkAdded => {
            if zh {
                format!("已添加 {count} 个项目。")
            } else {
                format!("{count} {} added.", items_word(count))
            }
        }
        TransferAnnouncement::BulkRemoved => {
            if zh {
                format!("已移除 {count} 个项目。")
            } else {
                format!("{count} {} removed.", items_word(count))
            }
        }
    }
}

/// Build one icon action with a focusable disabled contract and busy announcement.
fn action_button(
    host: nsh_core::NodeId,
    label: SharedString,
    icon_content: NodeContent,
    disabled: impl Fn() -> bool + Copy + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    message: SharedString,
    on_activate: impl Fn() + 'static,
) -> View {
    let enabled = move || !disabled();
    let label_for_name = label.clone();
    let message = stored(message);
    let button = view()
        .flex_shrink_0()
        .w(px(24.))
        .h(px(24.))
        .items_center()
        .justify_center()
        .rounded(theme::radius_inner)
        .text_color(theme::foreground)
        .role(AccessibilityRole::Button)
        .label(label_for_name)
        .optional_accessibility_description(move || {
            let reason = (!message.get().as_ref().is_empty()).then(|| message.get());
            interaction::disabled_accessibility_description(disabled(), reason, None)
        })
        .accessibility_state(move || AccessibilityState {
            busy: busy() && !disabled(),
            ..Default::default()
        })
        .tooltip(super::field::tip(move || message.get()))
        .child(icon_content.render(host, "icon"));
    let button = interaction::apply_disabled_contract(button, disabled, DisabledTabStop::Focusable);
    let button = interaction::interactive_chrome(
        button,
        enabled,
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    );
    interaction::guarded_press(button, move || disabled() || busy(), move |_| on_activate())
}

/// A controlled dual-panel collection input for choosing and ordering values.
#[component]
pub fn TransferList(props: TransferListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let host = cx.__host();
    let owner = Owner::current();
    let query = signal(String::new());
    let busy = use_context::<TransferListBusy>()
        .map(|busy| busy.0)
        .unwrap_or_else(|| Prop::from(false));
    let frozen = move || props.is_disabled.get() || busy.get();
    let focused_action = signal(None::<(u8, SharedString)>);
    let focused_action_index = signal(0usize);
    let selected_action_refs: Rc<RefCell<Vec<(SharedString, ElementRef)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let available_action_refs: Rc<RefCell<Vec<(SharedString, ElementRef)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let selected_panel_ref = element_ref();
    let available_panel_ref = element_ref();
    let search_control = component_ref::<crate::TextInput>();
    let previous_value = stored(props.value.get_untracked());
    let pending_announcement: Stored<
        Option<(Vec<SharedString>, bool, TransferAnnouncement)>,
    > = stored(None);
    let selected_refs_for_focus = selected_action_refs.clone();
    let available_refs_for_focus = available_action_refs.clone();
    effect(move || {
        let current = props.value.get();
        let previous = previous_value.replace(current.clone());
        if previous == current {
            return;
        }
        if let Some((values, is_add, kind)) = pending_announcement.replace(None)
            && values
                .iter()
                .all(|value| current.contains(value) == is_add)
        {
            announce_for_accessibility(transfer_announcement(kind, current.len()));
        }
        let Some((side, key)) = focused_action.get_untracked() else {
            return;
        };
        let index = focused_action_index.get_untracked();
        focused_action.set(None);
        let has_search = props.has_search.get_untracked();
        let panel = if side == 0 {
            selected_panel_ref
        } else {
            available_panel_ref
        };
        let refs_for_restore = if side == 0 {
            selected_refs_for_focus.clone()
        } else {
            available_refs_for_focus.clone()
        };
        after_answer(move || {
            let refs = refs_for_restore.borrow();
            if refs
                .iter()
                .any(|(candidate, node)| candidate == &key && node.node().is_some())
            {
                return;
            }
            let target = refs
                .get(index)
                .or_else(|| index.checked_sub(1).and_then(|i| refs.get(i)))
                .map(|(_, node)| *node);
            {
                if let Some(target) = target
                    && target.node().is_some()
                {
                    target.focus();
                } else if has_search {
                    if let Some(api) = search_control.api::<crate::TextEntryApi>() {
                        api.focus();
                    }
                } else if panel.node().is_some() {
                    panel.focus();
                }
            }
        });
    });
    // JS isReorderable callbacks are resolved asynchronously; native callbacks resolve immediately.
    let reorder_cache: Signal<HashMap<SharedString, bool>> = signal(HashMap::new());
    let reorder_generation = stored(0u64);
    effect(move || {
        let options = props.options.get();
        let Some(reorderable) = props.reorderable.get() else {
            reorder_cache.set(HashMap::new());
            return;
        };
        let Some(callback) = reorderable.is_reorderable.clone() else {
            reorder_cache.set(HashMap::new());
            return;
        };
        let generation = reorder_generation.get().wrapping_add(1);
        reorder_generation.replace(generation);
        let pending: Vec<_> = options
            .into_iter()
            .map(|option| {
                let value = option.value.clone();
                let reply = callback.call(value.clone());
                (value, reply)
            })
            .collect();
        let task = spawn(async move {
            let mut next = HashMap::new();
            for (value, reply) in pending {
                if let Ok(allowed) = reply.await {
                    next.insert(value, allowed);
                }
            }
            if reorder_generation.get() == generation {
                reorder_cache.set(next);
            }
        });
        cleanup(move || task.cancel());
    });
    let allowed = move |value: &SharedString| -> bool {
        let Some(reorderable) = props.reorderable.get_untracked() else {
            return true;
        };
        if reorderable.is_reorderable.is_none() {
            return true;
        }
        reorder_cache.with(|map| map.get(value).copied().unwrap_or(false))
    };
    let emit = move |next: Vec<SharedString>| {
        if props.is_disabled.get_untracked() || busy.get_untracked() {
            return;
        }
        if let Some(callback) = props.on_change.get_untracked() {
            let done = callback.call(next);
            owner_call(owner, done, "TransferList onChange");
        }
    };
    let selected_label = move || {
        props
            .selected_label
            .get()
            .unwrap_or_else(|| local("Selected", "已选择").into())
    };
    let available_label = move || {
        props
            .available_label
            .get()
            .unwrap_or_else(|| local("Available", "可用").into())
    };
    let selected_empty = move || {
        props
            .selected_empty_text
            .get()
            .unwrap_or_else(|| local("No selected options", "没有已选项").into())
    };
    let available_empty = move || {
        props
            .available_empty_text
            .get()
            .unwrap_or_else(|| local("No available options", "没有可用项").into())
    };
    let empty_search_content = move |slot: &'static str| -> NodeContent {
        let content = props.empty_search_text.get().unwrap_or_else(|| {
            NodeContent::Text(local("No results", "无匹配结果").into())
        });
        content.with_host_scope(host, slot)
    };
    let move_selected = move |key: &SharedString, direction: i32| {
        if frozen() {
            return;
        }
        let Some(reorderable) = props.reorderable.get_untracked() else {
            return;
        };
        let current = props.value.get_untracked();
        let option_values: HashSet<SharedString> = props
            .options
            .get_untracked()
            .into_iter()
            .map(|option| option.value)
            .collect();
        let shown: Vec<SharedString> = current
            .iter()
            .filter(|item| option_values.contains(*item))
            .cloned()
            .collect();
        let Some(from) = shown.iter().position(|item| item == key) else {
            return;
        };
        if !allowed(key) {
            return;
        }
        let to = from as i32 + direction;
        if to < 0 || to as usize >= shown.len() {
            return;
        }
        let target = to as usize;
        let prefix_len = shown.iter().take_while(|value| !allowed(value)).count();
        let suffix_len = shown.iter().rev().take_while(|value| !allowed(value)).count();
        if direction < 0 && target < prefix_len {
            return;
        }
        if direction > 0 && target >= shown.len().saturating_sub(suffix_len) {
            return;
        }
        let next = reordered_values(&current, &shown, key, target);
        let final_index = next.iter().position(|item| item == key).unwrap_or(0);
        reorderable.reorder(owner, key.clone(), final_index);
    };

    let selected_panel = move || {
        selected_action_refs.borrow_mut().clear();
        let normalized = query.get().trim().to_lowercase();
        let options: HashMap<SharedString, TransferListOption> = props
            .options
            .get()
            .into_iter()
            .map(|option| (option.value.clone(), option))
            .collect();
        let value = props.value.get();
        let disabled = props.is_disabled.get();
        let busy_now = busy.get();
        let selected: Vec<TransferListOption> = value
            .iter()
            .filter_map(|option_value| options.get(option_value).cloned())
            .filter(|option| matches_query(option, &normalized))
            .collect();
        let shown_values: Vec<SharedString> = value
            .iter()
            .filter(|item| options.contains_key(*item))
            .cloned()
            .collect();
        let prefix_len = shown_values
            .iter()
            .take_while(|value| !allowed(value))
            .count();
        let suffix_len = shown_values
            .iter()
            .rev()
            .take_while(|value| !allowed(value))
            .count();
        let can_clear = props.has_clear.get()
            && value.iter().any(|option_value| {
                options
                    .get(option_value)
                    .is_some_and(|option| !option.is_transfer_disabled)
            });
        let has_reorder = props.reorderable.get().is_some() && normalized.is_empty();
        let label = selected_label();
        let header_label = label.clone();
        let header = view()
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .border_b_1()
            .border_color(theme::border)
            .child(
                text(header_label)
                    .text_type(crate::TextType::Label)
                    .color(Some(crate::TextColor::Secondary)),
            )
            .when(props.has_clear.get(), |header| {
                header.child(
                    view()
                        .accessibility_state(move || AccessibilityState {
                            busy: busy_now && can_clear,
                            ..Default::default()
                        })
                        .child(
                            crate::link(move || local("Clear", "清空"))
                                .is_disabled(!can_clear || disabled)
                                .click_handler(Some(crate::ButtonClickHandler::new(move |_| {
                                    if frozen() {
                                        return;
                                    }
                                    let options: HashMap<SharedString, TransferListOption> =
                                        props
                                            .options
                                            .get_untracked()
                                            .into_iter()
                                            .map(|option| (option.value.clone(), option))
                                            .collect();
                                    let current = props.value.get_untracked();
                                    let next: Vec<SharedString> = current
                                        .iter()
                                        .filter(|value| {
                                            !options
                                                .get(*value)
                                                .is_some_and(|option| !option.is_transfer_disabled)
                                        })
                                        .cloned()
                                        .collect();
                                    let removed: Vec<SharedString> = current
                                        .iter()
                                        .filter(|value| !next.contains(value))
                                        .cloned()
                                        .collect();
                                    if !removed.is_empty() {
                                        pending_announcement.replace(Some((
                                            removed,
                                            false,
                                            TransferAnnouncement::BulkRemoved,
                                        )));
                                    }
                                    emit(next);
                                }))),
                        ),
                )
            });
        let body = if selected.is_empty() {
            let content = if normalized.is_empty() {
                NodeContent::Text(selected_empty().into())
            } else {
                empty_search_content("empty-search-selected")
            };
            view()
                .items_center()
                .justify_center()
                .min_h(px(192.))
                .p(px(16.))
                .child(dynamic(move || content.render(host, "empty")))
                .into_element()
        } else {
            let mut list = view()
                .role(AccessibilityRole::List)
                .label(label.clone())
                .w_full()
                .flex_col()
                .py(px(4.));
            for option in selected {
                let option_value = option.value.clone();
                let list_disabled = disabled;
                let row_transfer_disabled = list_disabled || option.is_transfer_disabled;
                let option_label = option.label.clone();
                let icon = if let Some(render) = props.render_option.get() {
                    render.render(
                        host,
                        format!("option:selected:{}", option_value),
                        option.clone(),
                    )
                } else {
                    text(option.label.clone())
                        .min_w(px(0.))
                        .flex_1()
                        .truncate()
                        .into_element()
                };
                let default_disabled: SharedString = if list_disabled {
                    format!("{} {} {}", local("Cannot transfer", "无法移动"), option.label, local("in this list", "（列表已禁用）")).into()
                } else {
                    format!("{} {}", local("Cannot transfer", "无法移动"), option.label).into()
                };
                let tooltip_message: Option<SharedString> = if row_transfer_disabled {
                    Some(if list_disabled {
                        default_disabled
                    } else {
                        option
                            .disabled_message
                            .clone()
                            .unwrap_or(default_disabled)
                    })
                } else {
                    None
                };
                let mut actions = view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .gap(px(2.));
                if has_reorder && allowed(&option_value) {
                    let up_key = option_value.clone();
                    let down_key = option_value.clone();
                    let from = shown_values
                        .iter()
                        .position(|item| item == &option_value)
                        .unwrap_or(0);
                    let can_up = from > prefix_len;
                    let can_down = from + 1 < shown_values.len().saturating_sub(suffix_len);
                    let disabled_up = list_disabled || !can_up;
                    let disabled_down = list_disabled || !can_down;
                    actions = actions
                        .child(action_button(
                            host,
                            format!("{} {}", local("Move up", "上移"), option.label).into(),
                            action_icon("arrowUp", IconSize::Sm),
                            move || disabled_up,
                            move || busy_now,
                            SharedString::default(),
                            move || move_selected(&up_key, -1),
                        ))
                        .child(action_button(
                            host,
                            format!("{} {}", local("Move down", "下移"), option.label).into(),
                            action_icon("arrowDown", IconSize::Sm),
                            move || disabled_down,
                            move || busy_now,
                            SharedString::default(),
                            move || move_selected(&down_key, 1),
                        ));
                }
                let remove_key = option_value.clone();
                let remove_disabled = row_transfer_disabled;
                let remove_ref = element_ref();
                let remove_index = selected_action_refs.borrow().len();
                let focus_key = option_value.clone();
                let blur_key = option_value.clone();
                let announce_label = option.label.clone();
                let remove_action = action_button(
                    host,
                    format!("{} {}", local("Remove", "移除"), option.label).into(),
                    action_icon("close", IconSize::Sm),
                    move || remove_disabled,
                    move || busy_now,
                    tooltip_message.clone().unwrap_or_default(),
                    {
                        let key = option_value.clone();
                        move || {
                            if frozen() {
                                return;
                            }
                            let next: Vec<SharedString> = props
                                .value
                                .get_untracked()
                                .into_iter()
                                .filter(|value| value != &key)
                                .collect();
                            if focused_action.get_untracked().is_none() {
                                focused_action.set(Some((0, key.clone())));
                                focused_action_index.set(remove_index);
                            }
                            pending_announcement.replace(Some((
                                vec![key.clone()],
                                false,
                                TransferAnnouncement::Removed(announce_label.clone()),
                            )));
                            emit(next);
                        }
                    },
                )
                .element_ref(&remove_ref)
                .on_focus(move || {
                    focused_action.set(Some((0, focus_key.clone())));
                    focused_action_index.set(remove_index);
                })
                .on_blur(move || {
                    if focused_action
                        .get_untracked()
                        .is_some_and(|(side, key)| side == 0 && key == blur_key)
                    {
                        focused_action.set(None);
                    }
                });
                selected_action_refs
                    .borrow_mut()
                    .push((option_value.clone(), remove_ref));
                actions = actions.child(remove_action);
                let row_disabled = row_transfer_disabled;
                list = list.child(
                    view()
                        .web_element(WebElement::Li)
                        .style_with(move |s| inline_row(s, effective_rtl()))
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .min_h(px(28.))
                        .px(px(12.))
                        .py(px(4.))
                        .rounded(theme::radius_inner)
                        .text_size(px(14.))
                        .line_height(LineHeight::Points(px(20.)))
                        .text_color(theme::foreground)
                        .style_when(move || row_disabled, |s| s.opacity(0.5))
                        .hover(move |s| {
                            if !row_disabled && !busy_now {
                                s.bg(theme::neutral())
                            } else {
                                s
                            }
                        })
                        .child(icon)
                        .child(actions),
                );
            }
            scroll()
                .w_full()
                .min_h(px(192.))
                .max_h(px(320.))
                .child(list)
                .into_element()
        };
        view()
            .element_ref(&selected_panel_ref)
            .role(AccessibilityRole::Group)
            .label(label)
            .flex_1()
            .min_w(px(0.))
            .flex_col()
            .child(header)
            .child(body)
            .into_element()
    };

    let available_panel = move || {
        available_action_refs.borrow_mut().clear();
        let normalized = query.get().trim().to_lowercase();
        let options = props.options.get();
        let selected: HashSet<SharedString> = props.value.get().into_iter().collect();
        let available: Vec<TransferListOption> = options
            .iter()
            .filter(|option| {
                !selected.contains(&option.value) && matches_query(option, &normalized)
            })
            .cloned()
            .collect();
        let disabled = props.is_disabled.get();
        let busy_now = busy.get();
        let can_add_all = props.has_select_all.get()
            && props
                .options
                .get()
                .iter()
                .any(|option| !option.is_transfer_disabled && !selected.contains(&option.value));
        let label = available_label();
        let header_label = label.clone();
        let header = view()
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .border_b_1()
            .border_color(theme::border)
            .child(
                text(header_label)
                    .text_type(crate::TextType::Label)
                    .color(Some(crate::TextColor::Secondary)),
            )
            .when(props.has_select_all.get(), |header| {
                header.child(
                    view()
                        .accessibility_state(move || AccessibilityState {
                            busy: busy_now && can_add_all,
                            ..Default::default()
                        })
                        .child(
                            crate::link(move || local("Add all", "全部添加"))
                                .is_disabled(!can_add_all || disabled)
                                .click_handler(Some(crate::ButtonClickHandler::new(move |_| {
                                    if frozen() {
                                        return;
                                    }
                                    let current = props.value.get_untracked();
                                    let mut next = current.clone();
                                    let mut added = Vec::new();
                                    for option in props.options.get_untracked() {
                                        if !option.is_transfer_disabled
                                            && !next.contains(&option.value)
                                        {
                                            added.push(option.value.clone());
                                            next.push(option.value);
                                        }
                                    }
                                    if next != current {
                                        pending_announcement.replace(Some((
                                            added,
                                            true,
                                            TransferAnnouncement::BulkAdded,
                                        )));
                                        emit(next);
                                    }
                                }))),
                        ),
                )
            });
        let body = if available.is_empty() {
            let content = if normalized.is_empty() {
                NodeContent::Text(available_empty().into())
            } else {
                empty_search_content("empty-search-available")
            };
            view()
                .items_center()
                .justify_center()
                .min_h(px(192.))
                .p(px(16.))
                .child(dynamic(move || content.render(host, "empty")))
                .into_element()
        } else {
            let mut list = view()
                .role(AccessibilityRole::List)
                .label(label.clone())
                .w_full()
                .flex_col()
                .py(px(4.));
            let ungrouped: Vec<TransferListOption> = available
                .iter()
                .filter(|option| option.group.as_deref().is_none_or(str::is_empty))
                .cloned()
                .collect();
            let mut groups: Vec<(SharedString, Vec<TransferListOption>)> = Vec::new();
            for option in &available {
                if let Some(group) = option.group.as_ref().filter(|group| !group.is_empty()) {
                    if let Some((_, rows)) = groups.iter_mut().find(|(name, _)| name == group) {
                        rows.push(option.clone());
                    } else {
                        groups.push((group.clone(), vec![option.clone()]));
                    }
                }
            }
            let render_rows = |rows: Vec<TransferListOption>, list: &mut View| {
                for option in rows {
                    let option_value = option.value.clone();
                    let list_disabled = disabled;
                    let row_transfer_disabled = list_disabled || option.is_transfer_disabled;
                    let add_key = option_value.clone();
                    let label_content = if let Some(render) = props.render_option.get() {
                        render.render(
                            host,
                            format!("option:available:{}", option_value),
                            option.clone(),
                        )
                    } else {
                        text(option.label.clone())
                            .min_w(px(0.))
                            .flex_1()
                            .truncate()
                            .into_element()
                    };
                    let default_disabled: SharedString = if list_disabled {
                        format!("{} {} {}", local("Cannot transfer", "无法移动"), option.label, local("in this list", "（列表已禁用）")).into()
                    } else {
                        format!("{} {}", local("Cannot transfer", "无法移动"), option.label).into()
                    };
                    let tooltip_message: Option<SharedString> = if row_transfer_disabled {
                        Some(if list_disabled {
                            default_disabled
                        } else {
                            option
                                .disabled_message
                                .clone()
                                .unwrap_or(default_disabled)
                        })
                    } else {
                        None
                    };
                    let add_ref = element_ref();
                    let add_index = available_action_refs.borrow().len();
                    let focus_key = option_value.clone();
                    let blur_key = option_value.clone();
                    let announce_label = option.label.clone();
                    let action = action_button(
                        host,
                        format!("{} {}", local("Add", "添加"), option.label).into(),
                        add_icon(),
                        move || row_transfer_disabled,
                        move || busy_now,
                        tooltip_message.unwrap_or_default(),
                        {
                            let key = option_value.clone();
                            move || {
                                if frozen() {
                                    return;
                                }
                                let mut next = props.value.get_untracked();
                                if !next.contains(&key) {
                                    next.push(key.clone());
                                    if focused_action.get_untracked().is_none() {
                                        focused_action.set(Some((1, key.clone())));
                                        focused_action_index.set(add_index);
                                    }
                                    pending_announcement.replace(Some((
                                        vec![key.clone()],
                                        true,
                                        TransferAnnouncement::Added(announce_label.clone()),
                                    )));
                                    emit(next);
                                }
                            }
                        },
                    )
                    .element_ref(&add_ref)
                    .on_focus(move || {
                        focused_action.set(Some((1, focus_key.clone())));
                        focused_action_index.set(add_index);
                    })
                    .on_blur(move || {
                        if focused_action
                            .get_untracked()
                            .is_some_and(|(side, key)| side == 1 && key == blur_key)
                        {
                            focused_action.set(None);
                        }
                    });
                    available_action_refs
                        .borrow_mut()
                        .push((option_value.clone(), add_ref));
                    let row_disabled = row_transfer_disabled;
                    let row = view()
                        .web_element(WebElement::Li)
                        .style_with(move |s| inline_row(s, effective_rtl()))
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .min_h(px(28.))
                        .px(px(12.))
                        .py(px(4.))
                        .rounded(theme::radius_inner)
                        .text_size(px(14.))
                        .line_height(LineHeight::Points(px(20.)))
                        .text_color(theme::foreground)
                        .style_when(move || row_disabled, |s| s.opacity(0.5))
                        .hover(move |s| {
                            if !row_disabled && !busy_now {
                                s.bg(theme::neutral())
                            } else {
                                s
                            }
                        })
                        .child(label_content)
                        .child(action);
                    *list = list.clone().child(row);
                }
            };
            let multi_group = !groups.is_empty();
            if !ungrouped.is_empty() {
                if multi_group {
                    list = list.child(
                        view()
                            .px(px(12.))
                            .py(px(4.))
                            .child(
                                text(local("Ungrouped", "未分组"))
                                    .text_type(crate::TextType::Body)
                                    .weight(Some(crate::TextWeight::Bold))
                                    .color(Some(crate::TextColor::Primary)),
                            ),
                    );
                }
                render_rows(ungrouped, &mut list);
            }
            for (group, rows) in groups {
                list = list.child(
                    view()
                        .px(px(12.))
                        .py(px(4.))
                        .child(
                            text(group)
                                .text_type(crate::TextType::Body)
                                .weight(Some(crate::TextWeight::Bold))
                                .color(Some(crate::TextColor::Primary)),
                        ),
                );
                render_rows(rows, &mut list);
            }
            scroll()
                .w_full()
                .min_h(px(192.))
                .max_h(px(320.))
                .child(list)
                .into_element()
        };
        view()
            .element_ref(&available_panel_ref)
            .role(AccessibilityRole::Group)
            .label(label)
            .flex_1()
            .min_w(px(0.))
            .flex_col()
            .style_with(|s| s.border_s(px(1.)).border_color(theme::border))
            .child(header)
            .child(body)
            .into_element()
    };

    let heading = dynamic(move || {
        let label = props.label.get();
        let is_hidden = props.is_label_hidden.get();
        let description = props.description.get();
        let mut heading = view().flex_col().gap(px(4.)).px(px(12.)).pt(px(4.));
        if is_hidden {
            heading = heading.child(crate::visually_hidden(label.clone()));
        } else {
            heading = heading.child(
                text(label.clone())
                    .text_type(crate::TextType::Label)
                    .display(crate::TextDisplay::Block),
            );
        }
        if let Some(description) = description {
            heading = heading.child(
                text(description)
                    .text_type(crate::TextType::Supporting)
                    .display(crate::TextDisplay::Block)
                    .color(Some(crate::TextColor::Secondary)),
            );
        }
        heading
    });
    let search_label = move || {
        props.search_label.get().unwrap_or_else(|| {
            format!("{} {}", local("Search", "搜索"), props.label.get()).into()
        })
    };
    let search_control = when(
        move || props.has_search.get(),
        move || {
            view().p(px(12.)).child(
                crate::text_input(search_label())
                    .component_ref(&search_control)
                    .input_type(crate::TextInputType::Search)
                    .is_label_hidden(true)
                    .has_clear(true)
                    .is_disabled(props.is_disabled)
                    .value(move || SharedString::from(query.get()))
                    .placeholder(Some(
                        props
                            .search_placeholder
                            .get()
                            .unwrap_or_else(|| local("Search…", "搜索…").into()),
                    ))
                    .start_icon(Some(NodeContent::new(|| {
                        crate::icon("search")
                            .size(IconSize::Sm)
                            .color(crate::IconColor::Secondary)
                    })))
                    .on_change(Some(super::text_entry::TextEntryChangeHandler::new(
                        move |(value, _)| {
                            let next = value.to_string();
                            query.set(next.clone());
                            let normalized = next.trim().to_lowercase();
                            if normalized.is_empty() {
                                announce_for_accessibility("");
                            } else {
                                let count = props
                                    .options
                                    .get_untracked()
                                    .iter()
                                    .filter(|option| matches_query(option, &normalized))
                                    .count();
                                if count > 0 {
                                    if local("en", "zh") == "zh" {
                                        announce_for_accessibility(format!(
                                            "找到 {count} 个项目。"
                                        ));
                                    } else {
                                        announce_for_accessibility(format!(
                                            "{count} {} found.",
                                            items_word(count)
                                        ));
                                    }
                                }
                            }
                        },
                    ))),
            )
        },
    );
    let panels = view()
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_start()
        .min_w(px(0.))
        .child(dynamic(selected_panel))
        .child(dynamic(available_panel));

    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .child(heading)
        .child(search_control)
        .child(panels)
}
