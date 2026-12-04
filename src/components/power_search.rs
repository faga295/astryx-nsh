mod custom;
pub use custom::{PowerSearchCustomEditorProps, PowerSearchEditorValue};
mod dates;
mod draft;
mod editor;
mod model;
mod nested;
mod overrides;
mod result_count;
mod sheet;
pub(crate) use overrides::PowerSearchSaveBridge;
pub use overrides::*;
mod suggestions;
mod token_text;
use super::{
    field::local,
    tokenizer::{ClearAllMessage, Removable},
};
use crate::{
    ButtonClickHandler, CallbackProp, DialogPurpose, FieldSize, FieldStatusPlacement, InputStatus,
    NodeContent, PairRenderer, SearchSource, SearchableItem, SelectorItem, SyncCallbackProp,
    TokenizerChange, TokenizerChangeType,
};
pub use model::*;
use nsh_core::{element::input, prelude::*};
use serde_json::{Value, json};
use std::rc::Rc;
use suggestions::suggestions;

const MAX_BROWSE_MENU_ITEMS: u32 = 1000;

fn suggestion_limit(browsing: bool, max_search_results: u32) -> u32 {
    if browsing {
        MAX_BROWSE_MENU_ITEMS
    } else {
        max_search_results.min(MAX_BROWSE_MENU_ITEMS)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum PowerSearchChangeType {
    Add,
    Edit,
    Remove,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct PowerSearchProps {
    #[prop(default = crate::PopoverPresentation::Adaptive)]
    pub presentation: Prop<crate::PopoverPresentation>,
    pub handle_ref:
        Prop<Option<super::control_ref::ControlRef<super::search_handles::PowerSearchHandle>>>,
    pub config: Prop<PowerSearchConfig>,
    pub components: Prop<Option<PowerSearchComponents>>,
    pub filters: Prop<Vec<PowerSearchFilter>>,
    pub on_change:
        Prop<Option<SyncCallbackProp<(Vec<PowerSearchFilter>, PowerSearchChangeType, u32)>>>,
    pub label: Prop<Option<SharedString>>,
    #[prop(default = true)]
    pub is_label_hidden: Prop<bool>,
    pub on_focus: Prop<Option<crate::TextEntryHandler>>,
    pub on_blur: Prop<Option<crate::TextEntryHandler>>,
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub has_auto_focus: Prop<bool>,
    #[prop(default = true)]
    pub has_clear: Prop<bool>,
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub start_icon: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub result_count: Prop<Option<NodeContent>>,
    pub status: Prop<Option<InputStatus>>,
    #[prop(default)]
    pub status_variant: Prop<FieldStatusPlacement>,
    pub menu_width: Prop<Option<f32>>,
    #[prop(default = 10u32)]
    pub max_search_results: Prop<u32>,
    #[prop(default = 10u32)]
    pub max_operator_menu_items: Prop<u32>,
    #[prop(default = 40u32)]
    pub max_token_length: Prop<u32>,
    #[prop(default)]
    pub token_overflow_behavior: Prop<crate::TokenizerOverflowBehavior>,
    pub popover_save_button_label: Prop<Option<SharedString>>,
    #[prop(rename = "timezoneID")]
    pub timezone_id: Prop<Option<SharedString>>,
    #[prop(default)]
    pub size: Prop<FieldSize>,
}
#[derive(Clone, Debug, PartialEq)]
struct Editor {
    field: PowerSearchField,
    operator: PowerSearchOperator,
    original: Option<(usize, PowerSearchFilter)>,
}
fn clear_message(has_read_only: bool) -> &'static str {
    if has_read_only {
        local("Editable filters removed", "已移除可编辑的筛选条件")
    } else {
        local("All filters removed", "已移除全部筛选条件")
    }
}

/// Compose named filters and send the changed filter index back to its owner.
#[component]
pub fn PowerSearch(props: PowerSearchProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let owner = Owner::current();
    let editor = signal(None::<Editor>);
    let draft = signal(Value::Null);
    let text_value = signal(String::new());
    let frozen = move || props.is_disabled.get() || props.is_read_only.get();
    let can_remove = move |item: &SearchableItem| {
        !frozen()
            && item.id.parse::<usize>().ok().is_some_and(|i| {
                props
                    .filters
                    .with(|f| f.get(i).is_some_and(|f| f.is_read_only != Some(true)))
            })
    };
    let emit = move |next: Vec<PowerSearchFilter>, kind: PowerSearchChangeType, index: usize| {
        if !frozen()
            && let Some(cb) = props.on_change.get_untracked()
        {
            let done = cb.call((next, kind, index as u32));
            owner.run(|| {
                spawn(async move {
                    if let Err(e) = done.await {
                        eprintln!("PowerSearch onChange: {e}");
                    }
                })
            });
        }
    };
    let start = move |field: PowerSearchField,
                      op: PowerSearchOperator,
                      original: Option<(usize, PowerSearchFilter)>| {
        let initial = original
            .as_ref()
            .map(|(_, f)| f.value.0.clone())
            .unwrap_or(Value::Null);
        let input =
            editor::initial_text(&initial, &op, props.timezone_id.get_untracked().as_deref());
        draft.set(initial);
        text_value.set(input);
        editor.set(Some(Editor {
            field,
            operator: op,
            original,
        }));
    };
    let finish = move |ed: Editor, filter: Option<PowerSearchFilter>| {
        if frozen() {
            return;
        }
        let mut next = props.filters.get_untracked();
        if let Some((index, original)) = ed.original {
            if next.get(index) == Some(&original) && original.is_read_only != Some(true) {
                if let Some(filter) = filter {
                    next[index] = filter;
                    emit(next, PowerSearchChangeType::Edit, index);
                } else {
                    next.remove(index);
                    emit(next, PowerSearchChangeType::Remove, index);
                }
            }
        } else if let Some(filter) = filter {
            let index = next.len();
            next.push(filter);
            emit(next, PowerSearchChangeType::Add, index);
        }
        editor.set(None);
    };
    let save = move |ed: Editor, value: Value| {
        let filter = PowerSearchFilter {
            field: ed.field.key.clone(),
            operator: ed.operator.key.clone(),
            value: PowerSearchFilterValue(value),
            is_read_only: None,
        };
        finish(ed, Some(filter));
    };
    let add = move |key: &str| {
        let config = props.config.get_untracked();
        let Ok((field_key, operator, value)) =
            serde_json::from_str::<(String, Option<String>, Option<Value>)>(key)
        else {
            return;
        };
        let Some(f) = config.fields.iter().find(|f| f.key.as_ref() == field_key) else {
            return;
        };
        let Some(op) = f.operator(operator.as_deref()) else {
            return;
        };
        if let Some(value) =
            value.or_else(|| (op.value.r#type.as_ref() == "empty").then(|| json!({"type":"empty"})))
        {
            save(
                Editor {
                    field: f.clone(),
                    operator: op.clone(),
                    original: None,
                },
                value,
            );
        } else {
            start(f.clone(), op.clone(), None);
        }
    };
    let source = SearchSource {
        bootstrap: CallbackProp::sync(move |()| suggestions(&props.config.get(), "")),
        search: CallbackProp::sync(move |(q, _): (SharedString, _)| {
            suggestions(&props.config.get(), &q)
        }),
        cancel: None,
    };
    let custom_labels = signal(std::collections::BTreeMap::new());
    effect(move || {
        let filters = props.filters.get();
        let config = props.config.get();
        let mut tasks = Vec::new();
        for (index, filter) in filters.iter().enumerate() {
            if filter.value.0.get("type").and_then(Value::as_str) != Some("custom") {
                continue;
            }
            let formatter = config
                .fields
                .iter()
                .find(|field| field.key == filter.field)
                .and_then(|field| field.operator(Some(&filter.operator)))
                .and_then(|op| op.value.get_string.clone());
            if let (Some(format), Some(raw)) = (
                formatter,
                filter.value.0.get("value").and_then(Value::as_str),
            ) {
                tasks.push((index, format.call(raw.to_owned().into()), filter.clone()));
            }
        }
        if tasks.is_empty() {
            custom_labels.set(Default::default());
            return;
        }
        let task = spawn(async move {
            let mut labels = std::collections::BTreeMap::new();
            for (index, task, original) in tasks {
                if let Ok(label) = task.await {
                    labels.insert(index, (original, label));
                }
            }
            custom_labels.set(labels);
        });
        cleanup(move || task.cancel());
    });
    let items = move || {
        props.filters.with(|filters| {
            let config = props.config.get();
            filters
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let label = custom_labels.with(|labels| {
                        labels
                            .get(&i)
                            .filter(|(original, _)| original == f)
                            .map(|(_, v)| v.clone())
                    });
                    token_text::token(
                        i,
                        f,
                        &config,
                        props.timezone_id.get().as_deref(),
                        props.max_token_length.get(),
                        label,
                    )
                })
                .collect::<Vec<_>>()
        })
    };
    let browsing = signal(true);
    let sheet_open = signal(false);
    let count = result_count::ResultCount::new(props.result_count, sheet_open);
    let sheet_trigger = element_ref();
    let sheet_mode = computed(move || {
        sheet_open.get()
            || match props.presentation.get() {
                crate::PopoverPresentation::BottomSheet => true,
                crate::PopoverPresentation::Popover => false,
                crate::PopoverPresentation::Adaptive => {
                    !is_desktop() && (window().width.0 < 768. || window().height.0 < 500.)
                }
            }
    });
    let control = component_ref::<crate::Tokenizer>();
    let initial_mount = stored(true);
    let field_focused = stored(false);
    let swapping_focus = signal(false);
    effect(move || {
        if props.is_disabled.get() {
            sheet_open.set(false);
            editor.set(None);
        }
    });
    let wrapped_focus = crate::TextEntryHandler::new(move |event: crate::TextEntryEvent| {
        let was_focused = field_focused.replace(true);
        swapping_focus.set(false);
        if was_focused {
            return;
        }
        if let Some(handler) = props.on_focus.get_untracked() {
            let done = handler.call(event);
            owner.run(|| {
                spawn(async move {
                    let _ = done.await;
                });
            });
        }
    });
    let wrapped_blur = crate::TextEntryHandler::new(move |event: crate::TextEntryEvent| {
        if swapping_focus.get_untracked() {
            return;
        }
        if !field_focused.replace(false) {
            return;
        }
        if let Some(handler) = props.on_blur.get_untracked() {
            let done = handler.call(event);
            owner.run(|| {
                spawn(async move {
                    let _ = done.await;
                });
            });
        }
    });
    let focus_prop = Prop::new(Some(wrapped_focus));
    let blur_prop = Prop::new(Some(wrapped_blur));
    super::control_ref::ControlRef::install(props.handle_ref, move || {
        use super::search_handles::*;
        PowerSearchHandle(super::callback::UiCommand::new(move |command| {
            if sheet_mode.get_untracked() {
                match command {
                    SearchCommand::Focus => sheet_trigger.focus(),
                    SearchCommand::Blur => sheet_trigger.blur(),
                    _ => {}
                }
            } else if let Some(api) = control.api::<super::tokenizer::TokenizerApi>() {
                match command {
                    SearchCommand::Focus => api.focus(),
                    SearchCommand::Blur => api.blur(),
                    _ => {}
                }
            }
        }))
    });
    let render_token =
        move |item: &SearchableItem, remove: Option<&crate::DropdownMenuTriggerAction>| {
            let index = item.id.parse::<usize>().ok();
            let editable = remove.is_some() && can_remove(item);
            let details = move || {
                let i = index?;
                let filter = props.filters.with(|f| f.get(i).cloned())?;
                let config = props.config.get();
                let field = config
                    .fields
                    .iter()
                    .find(|f| f.key == filter.field)?
                    .clone();
                let op = field.operator(Some(&filter.operator))?.clone();
                Some((i, filter, config, field, op))
            };
            let click = move || {
                if !frozen()
                    && let Some((i, filter, _, field, op)) = details()
                    && filter.is_read_only != Some(true)
                {
                    start(field, op, Some((i, filter)));
                }
            };
            if let Some((i, filter, config, field, op)) = details()
                && let Some(render) = props
                    .components
                    .with(|all| all.as_ref()?.0.get(op.value.r#type.as_str())?.token.clone())
            {
                return render.render_snapshot(
                    _cx.__host(),
                    format!("override-token:{i}"),
                    PowerSearchTokenProps {
                        config,
                        filter,
                        field,
                        operator: op,
                        max_length: props.max_token_length.get(),
                        on_click: editable
                            .then(|| crate::DropdownMenuTriggerAction::new(move |_| click())),
                        on_remove: remove.filter(|_| editable).cloned(),
                        is_disabled: props.is_disabled.get(),
                        timezone_id: props.timezone_id.get(),
                    },
                );
            }

            crate::token()
                .label(item.label.clone())
                .size(move || match props.size.get() {
                    FieldSize::Sm => crate::ButtonSize::Sm,
                    FieldSize::Md => crate::ButtonSize::Md,
                    FieldSize::Lg => crate::ButtonSize::Lg,
                })
                .is_disabled(props.is_disabled)
                .click_handler(editable.then(|| ButtonClickHandler::new(move |_| click())))
                .remove_handler(
                    remove
                        .filter(|_| editable)
                        .cloned()
                        .map(|remove| ButtonClickHandler::new(move |_| remove.call())),
                )
                .into_element()
        };
    let start_icon = Prop::bind(move || {
        props
            .start_icon
            .get()
            .map(|icon| NodeContent::new(move || icon.render(_cx.__host(), "power-start-icon")))
    });
    let has_end = computed(move || {
        props
            .result_count
            .with(|value| value.as_ref().is_some_and(super::chat::visible))
            || props
                .end_content
                .with(|value| value.as_ref().is_some_and(super::chat::visible))
    });
    let end_lane = NodeContent::new(move || {
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .child(dynamic(move || {
                count
                    .content
                    .get()
                    .map(|value| value.render(_cx.__host(), "power-result-count"))
            }))
            .child(super::chat::slot(
                props.end_content,
                _cx.__host(),
                "power-end-content",
            ))
    });
    let end_content = Prop::bind(move || has_end.get().then(|| end_lane.clone()));
    let tokens = move |auto_focus: bool| {
        crate::tokenizer()
            .component_ref(&control)
            .presentation(crate::PopoverPresentation::Popover)
            .label(move || {
                props
                    .label
                    .get()
                    .unwrap_or_else(|| local("Search", "搜索").into())
            })
            .is_label_hidden(props.is_label_hidden)
            .on_focus(focus_prop)
            .on_blur(blur_prop)
            .has_entries_on_focus(true)
            .min_query_length(0u32)
            .debounce_ms(0u32)
            .has_clear(props.has_clear)
            .token_overflow_behavior(props.token_overflow_behavior)
            .end_content(end_content)
            .start_icon(start_icon)
            .placeholder(props.placeholder)
            .size(props.size)
            .menu_width(props.menu_width)
            .max_menu_items(move || {
                suggestion_limit(browsing.get(), props.max_search_results.get())
            })
            .on_change_query(move |query: &SharedString| browsing.set(query.trim().is_empty()))
            .value(items)
            .search_source(source.clone())
            .is_disabled(frozen)
            .disabled_message(props.disabled_message)
            .has_auto_focus(auto_focus)
            .status(props.status)
            .status_variant(props.status_variant)
            .on_change(Some(SyncCallbackProp::new(
                move |(next, detail): (Vec<SearchableItem>, TokenizerChange)| {
                    if frozen() {
                        return;
                    }
                    if detail.r#type == TokenizerChangeType::Add
                        && let Some(item) = detail.item
                    {
                        add(&item.id);
                    } else if detail.r#type == TokenizerChangeType::Remove {
                        let current = props.filters.get();
                        let mut kept = vec![];
                        let mut first = None;
                        for (i, f) in current.into_iter().enumerate() {
                            if f.is_read_only == Some(true)
                                || next.iter().any(|n| n.id.as_ref() == i.to_string())
                            {
                                kept.push(f);
                            } else {
                                first.get_or_insert(i);
                            }
                        }
                        if let Some(index) = first {
                            emit(kept, PowerSearchChangeType::Remove, index);
                        }
                    }
                },
            )))
            .render_token(Some(PairRenderer::new(move |item, remove| {
                render_token(item, Some(remove))
            })))
    };
    let candidate = move || editor::candidate(editor, draft, text_value, props.timezone_id);
    let editor_host = _cx.__host();
    let menu_limit = props.max_operator_menu_items;
    let timezone = props.timezone_id;
    let edit = when(
        move || !sheet_mode.get() && editor.get().is_some() && !frozen(),
        move || {
            let body = NodeContent::new(move || {
                if let Some(ed) = editor.get()
                    && let Some(render) = props.components.with(|all| {
                        all.as_ref()?
                            .0
                            .get(ed.operator.value.r#type.as_str())?
                            .editor
                            .clone()
                    })
                {
                    let original = ed.original.as_ref().map(|(_, f)| f);
                    return render.render_value(
                        editor_host,
                        "override-editor".into(),
                        PowerSearchEditorProps {
                            config: props.config.get(),
                            filter: PowerSearchPartialFilter {
                                field: ed.field.key.clone(),
                                operator: Some(ed.operator.key.clone()),
                                value: original.map(|f| f.value.clone()),
                            },
                            mode: if original.is_some() {
                                PowerSearchEditorMode::Edit
                            } else {
                                PowerSearchEditorMode::Create
                            },
                            on_save: PowerSearchSave::new(move |filter| {
                                if let Some(ed) = editor.get_untracked() {
                                    finish(ed, filter);
                                }
                            }),
                            on_cancel: crate::DropdownMenuTriggerAction::new(move |_| {
                                editor.set(None)
                            }),
                            save_button_label: props.popover_save_button_label.get(),
                            is_read_only: props.is_read_only.get(),
                            timezone_id: props.timezone_id.get(),
                        },
                    );
                }
                let controls = view()
                    .flex_row()
                    .gap(px(6.))
                    .child(when(
                        move || editor.get().is_some_and(|ed| ed.original.is_some()),
                        move || {
                            crate::button(move || local("Delete", "删除")).on_click(move || {
                                if let Some(ed) = editor.get_untracked() {
                                    finish(ed, None);
                                }
                            })
                        },
                    ))
                    .child(
                        crate::button(move || local("Cancel", "取消"))
                            .on_click(move || editor.set(None)),
                    )
                    .child(
                        crate::button(move || {
                            props
                                .popover_save_button_label
                                .get()
                                .unwrap_or_else(|| local("Apply", "应用").into())
                        })
                        .is_disabled(move || candidate().is_none())
                        .on_click(move || {
                            if let Some(value) = candidate()
                                && let Some(ed) = editor.get()
                            {
                                save(ed, value);
                            }
                        }),
                    );
                view()
                    .gap(px(8.))
                    .child(dynamic(move || {
                        editor::selectors(
                            props.config,
                            editor,
                            draft,
                            text_value,
                            Prop::bind(frozen),
                            save,
                        )
                    }))
                    .child(dynamic(move || {
                        editor::value_editor(
                            props.config,
                            editor,
                            draft,
                            text_value,
                            menu_limit,
                            timezone,
                            editor_host,
                            crate::PopoverPresentation::Adaptive,
                            Prop::bind(frozen),
                            save,
                        )
                    }))
                    .child(controls)
                    .into_element()
            });
            crate::components::dialog::dialog()
                .is_open(Some(true))
                .label(move || {
                    editor.get().map(|ed| {
                        ed.original
                            .and_then(|(i, _)| items().get(i).map(|item| item.label.clone()))
                            .unwrap_or(ed.field.label)
                    })
                })
                .purpose(DialogPurpose::Info)
                .on_open_change(move |open: &bool| {
                    if !*open {
                        editor.set(None);
                    }
                })
                .children(body)
        },
    );
    view()
        .child(dynamic(move || {
            let is_sheet = sheet_mode.get();
            let first_mount = initial_mount.replace(false);
            let auto_focus = first_mount && props.has_auto_focus.get_untracked();
            if !first_mount {
                if is_sheet {
                    editor.set(None);
                }
                if field_focused.get() && !props.is_disabled.get_untracked() {
                    swapping_focus.set(true);
                    owner.run(|| {
                        after_answer(move || {
                            if sheet_mode.get_untracked() {
                                sheet_trigger.focus();
                            } else if let Some(api) =
                                control.api::<super::tokenizer::TokenizerApi>()
                            {
                                api.focus_quiet();
                            }
                            after_answer(move || {
                                swapping_focus.set(false);
                            });
                        });
                    });
                }
            }
            if is_sheet {
                let sheet_props = PowerSearchProps {
                    start_icon,
                    end_content,
                    has_auto_focus: Prop::new(auto_focus),
                    on_focus: focus_prop,
                    on_blur: blur_prop,
                    ..props.clone()
                };
                return sheet::field(
                    sheet_props,
                    editor_host,
                    sheet_trigger,
                    sheet_open,
                    count,
                    move || {
                        sheet_open.set(false);
                        owner.run(|| {
                            after_answer(move || {
                                if sheet_mode.get_untracked() {
                                    sheet_trigger.focus();
                                } else if let Some(api) =
                                    control.api::<super::tokenizer::TokenizerApi>()
                                {
                                    api.focus();
                                }
                                count.returning.set(false);
                            })
                        });
                    },
                    items,
                    move |item| render_token(item, None),
                    emit,
                );
            }
            provide_context(Removable(Rc::new(can_remove)));
            provide_context(ClearAllMessage(clear_message));
            tokens(auto_focus).into_element()
        }))
        .child(edit)
}
