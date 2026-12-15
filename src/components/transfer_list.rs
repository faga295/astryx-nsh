//! Dual-list transfer picker with immediate value commits and optional reordering.
use super::{
    field::{effective_rtl, inline_row, local},
    icon::IconSize,
    text_entry::TextEntryChangeHandler,
};
use crate::{
    ButtonSize, ButtonVariant, IconColor, NodeContent, SyncCallbackProp, icon_button, link, text,
    theme,
};
use nsh_core::{LineHeight, WebElement, prelude::*};
use std::collections::{HashMap, HashSet};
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
        text("+")
            .text_size(px(16.))
            .line_height(LineHeight::Points(px(16.)))
            .font_weight(FontWeight::BOLD)
    })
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
    /// Message shown when the selected list is empty.
    pub selected_empty_text: Prop<Option<SharedString>>,
    /// Message shown when every option has been selected.
    pub available_empty_text: Prop<Option<SharedString>>,
    /// Shown in a list while the search matches none of its options.
    pub empty_search_text: Prop<Option<SharedString>>,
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

fn action_icon(name: &'static str, size: IconSize) -> NodeContent {
    NodeContent::new(move || crate::icon(name).size(size).color(IconColor::Inherit))
}

/// A controlled dual-panel collection input for choosing and ordering values.
#[component]
pub fn TransferList(props: TransferListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let owner = Owner::current();
    let query = signal(String::new());
    let busy = use_context::<TransferListBusy>()
        .map(|busy| busy.0)
        .unwrap_or_else(|| Prop::from(false));
    let frozen = move || props.is_disabled.get() || busy.get();
    // JS isReorderable callbacks are resolved asynchronously; native callbacks resolve immediately.
    let reorder_cache: Signal<HashMap<SharedString, bool>> = signal(HashMap::new());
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
        let pending: Vec<_> = options
            .into_iter()
            .map(|option| {
                let value = option.value.clone();
                let reply = callback.call(value.clone());
                (value, reply)
            })
            .collect();
        spawn(async move {
            let mut next = HashMap::new();
            for (value, reply) in pending {
                if let Ok(allowed) = reply.await {
                    next.insert(value, allowed);
                }
            }
            reorder_cache.set(next);
        });
    });
    let allowed = move |value: &SharedString| -> bool {
        let Some(reorderable) = props.reorderable.get_untracked() else {
            return true;
        };
        if reorderable.is_reorderable.is_none() {
            return true;
        }
        reorder_cache.with(|map| map.get(value).copied().unwrap_or(true))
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
    let empty_search = move || {
        props
            .empty_search_text
            .get()
            .unwrap_or_else(|| local("No results", "无匹配结果").into())
    };

    let move_selected = move |key: &SharedString, direction: i32| {
        if frozen() {
            return;
        }
        let Some(reorderable) = props.reorderable.get_untracked() else {
            return;
        };
        let current = props.value.get_untracked();
        let Some(from) = current.iter().position(|value| value == key) else {
            return;
        };
        if !allowed(key) {
            return;
        }
        let to = from as i32 + direction;
        if to < 0 || to as usize >= current.len() {
            return;
        }
        let to = to as usize;
        if let Some(other) = current.get(to)
            && !allowed(other)
            && (to == 0 || to + 1 >= current.len())
        {
            return;
        }
        let mut next: Vec<SharedString> = current
            .iter()
            .filter(|value| *value != key)
            .cloned()
            .collect();
        let insert_at = to.min(next.len());
        next.insert(insert_at, key.clone());
        let final_index = next
            .iter()
            .position(|value| value == key)
            .unwrap_or(insert_at);
        reorderable.reorder(owner, key.clone(), final_index);
    };

    let selected_panel = move || {
        let normalized = query.get().trim().to_lowercase();
        let options: HashMap<SharedString, TransferListOption> = props
            .options
            .get()
            .into_iter()
            .map(|option| (option.value.clone(), option))
            .collect();
        let value = props.value.get();
        let selected: Vec<TransferListOption> = value
            .iter()
            .filter_map(|option_value| options.get(option_value).cloned())
            .filter(|option| matches_query(option, &normalized))
            .collect();
        let can_clear = props.has_clear.get()
            && value.iter().any(|option_value| {
                options
                    .get(option_value)
                    .is_some_and(|option| !option.is_transfer_disabled)
            });
        let has_reorder = props.reorderable.get().is_some() && normalized.is_empty();
        let disabled = props.is_disabled.get();
        let busy_now = busy.get();
        let can_act = !disabled && !busy_now;
        let label = selected_label();
        let empty = if normalized.is_empty() {
            selected_empty()
        } else {
            empty_search()
        };
        let body = if selected.is_empty() {
            view()
                .items_center()
                .justify_center()
                .min_h(px(192.))
                .p(px(16.))
                .child(
                    text(empty)
                        .text_type(crate::TextType::Supporting)
                        .color(Some(crate::TextColor::Secondary)),
                )
                .into_element()
        } else {
            let mut list = view()
                .role(AccessibilityRole::List)
                .w_full()
                .flex_col()
                .py(px(4.));
            for option in selected {
                let option_value = option.value.clone();
                let is_disabled_option = disabled || busy_now || option.is_transfer_disabled;
                let mut actions = view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .gap(px(2.));
                if has_reorder {
                    let reorderable = props.reorderable.get().unwrap_or_default();
                    if allowed(&option_value) {
                        let up_key = option_value.clone();
                        let down_key = option_value.clone();
                        let can_up = value.first() != Some(&option_value);
                        let can_down = value.last() != Some(&option_value);
                        actions = actions
                            .child(
                                icon_button(
                                    format!(
                                        "{} {}",
                                        local("Move up", "上移"),
                                        option.label
                                    ),
                                    action_icon("arrowUp", IconSize::Sm),
                                )
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .is_disabled(!can_act || !can_up)
                                .on_click(move || move_selected(&up_key, -1)),
                            )
                            .child(
                                icon_button(
                                    format!(
                                        "{} {}",
                                        local("Move down", "下移"),
                                        option.label
                                    ),
                                    action_icon("arrowDown", IconSize::Sm),
                                )
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .is_disabled(!can_act || !can_down)
                                .on_click(move || move_selected(&down_key, 1)),
                            );
                    }
                }
                let remove_key = option_value.clone();
                actions = actions.child(
                    icon_button(
                        format!("{} {}", local("Remove", "移除"), option.label),
                        action_icon("close", IconSize::Sm),
                    )
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .is_disabled(is_disabled_option)
                    .tooltip(option.disabled_message.clone())
                    .on_click(move || {
                        if frozen() {
                            return;
                        }
                        let next: Vec<SharedString> = props
                            .value
                            .get_untracked()
                            .into_iter()
                            .filter(|value| value != &remove_key)
                            .collect();
                        emit(next);
                    }),
                );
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
                        .hover(move |s| {
                            if can_act && !is_disabled_option {
                                s.bg(theme::neutral())
                            } else {
                                s
                            }
                        })
                        .child(
                            text(option.label.clone())
                                .min_w(px(0.))
                                .flex_1()
                                .truncate(),
                        )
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
            .flex_1()
            .min_w(px(0.))
            .flex_col()
            .child(
                view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(theme::border)
                    .child(
                        text(label.clone())
                            .text_type(crate::TextType::Label)
                            .color(Some(crate::TextColor::Secondary)),
                    )
                    .when(props.has_clear.get(), |header| {
                        header.child(
                            link(move || local("Clear", "清空"))
                                .is_disabled(!can_clear || !can_act)
                                .click_handler(Some(crate::ButtonClickHandler::new(
                                    move |_| {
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
                                            .into_iter()
                                            .filter(|value| {
                                                options.get(value).is_some_and(|option| {
                                                    option.is_transfer_disabled
                                                })
                                            })
                                            .collect();
                                        emit(next);
                                    },
                                )),
                            ),
                        )
                    }),
            )
            .child(body)
            .into_element()
    };

    let available_panel = move || {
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
        let can_add_all = props.has_select_all.get()
            && props
                .options
                .get()
                .iter()
                .any(|option| !option.is_transfer_disabled && !selected.contains(&option.value));
        let disabled = props.is_disabled.get();
        let busy_now = busy.get();
        let can_act = !disabled && !busy_now;
        let label = available_label();
        let empty = if normalized.is_empty() {
            available_empty()
        } else {
            empty_search()
        };
        let body = if available.is_empty() {
            view()
                .items_center()
                .justify_center()
                .min_h(px(192.))
                .p(px(16.))
                .child(
                    text(empty)
                        .text_type(crate::TextType::Supporting)
                        .color(Some(crate::TextColor::Secondary)),
                )
                .into_element()
        } else {
            let mut list = view()
                .role(AccessibilityRole::List)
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
                    let is_disabled_option = disabled || busy_now || option.is_transfer_disabled;
                    let add_key = option_value.clone();
                    let action = icon_button(
                        format!("{} {}", local("Add", "添加"), option.label),
                        add_icon(),
                    )
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .is_disabled(is_disabled_option)
                    .tooltip(option.disabled_message.clone())
                    .on_click(move || {
                        if frozen() {
                            return;
                        }
                        let mut next = props.value.get_untracked();
                        if !next.contains(&add_key) {
                            next.push(add_key.clone());
                            emit(next);
                        }
                    });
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
                        .hover(move |s| {
                            if can_act && !is_disabled_option {
                                s.bg(theme::neutral())
                            } else {
                                s
                            }
                        })
                        .child(
                            text(option.label.clone())
                                .min_w(px(0.))
                                .flex_1()
                                .truncate(),
                        )
                        .child(action);
                    // Available rows use an add glyph supplied by a direction-neutral button label.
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
                                    .color(Some(crate::TextColor::Secondary)),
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
                                .color(Some(crate::TextColor::Secondary)),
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
            .flex_1()
            .min_w(px(0.))
            .flex_col()
            .border_l_1()
            .border_color(theme::border)
            .child(
                view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(theme::border)
                    .child(
                        text(label)
                            .text_type(crate::TextType::Label)
                            .color(Some(crate::TextColor::Secondary)),
                    )
                    .when(props.has_select_all.get(), |header| {
                        header.child(
                            link(move || local("Add all", "全部添加"))
                                .is_disabled(!can_add_all || !can_act)
                                .click_handler(Some(crate::ButtonClickHandler::new(
                                    move |_| {
                                        if frozen() {
                                            return;
                                        }
                                        let current = props.value.get_untracked();
                                        let mut next = current.clone();
                                        for option in props.options.get_untracked() {
                                            if !option.is_transfer_disabled
                                                && !next.contains(&option.value)
                                            {
                                                next.push(option.value);
                                            }
                                        }
                                        if next != current {
                                            emit(next);
                                        }
                                    },
                                )),
                            ),
                        )
                    }),
            )
            .child(body)
            .into_element()
    };

    let search_label = move || {
        props.search_label.get().unwrap_or_else(|| {
            format!(
                "{} {}",
                local("Search", "搜索"),
                props.label.get()
            )
            .into()
        })
    };
    dynamic(move || {
        let label = props.label.get();
        let is_hidden = props.is_label_hidden.get();
        let description = props.description.get();
        let disabled = props.is_disabled.get();
        let has_search = props.has_search.get();
        let mut heading = view().flex_col().gap(px(4.)).px(px(12.)).pt(px(4.));
        if is_hidden {
            heading = heading.child(
                crate::visually_hidden(label.clone()),
            );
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
        let mut root = view()
            .role(AccessibilityRole::Group)
            .label(label)
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .child(heading);
        if has_search {
            root = root.child(
                view()
                    .p(px(12.))
                    .child(
                        crate::text_input(search_label())
                            .input_type(crate::TextInputType::Search)
                            .is_label_hidden(true)
                            .has_clear(true)
                            .is_disabled(disabled)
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
                                    .color(IconColor::Secondary)
                            })))
                            .on_change(Some(TextEntryChangeHandler::new(
                                move |(value, _)| query.set(value.to_string()),
                            ))),
                    ),
            );
        }
        root = root.child(
            view()
                .flex_row()
                .items_start()
                .min_w(px(0.))
                .child(selected_panel())
                .child(available_panel()),
        );
        root
    })
}
