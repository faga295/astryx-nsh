use super::*;

pub(super) fn initial_text(
    initial: &Value,
    op: &PowerSearchOperator,
    timezone: Option<&str>,
) -> String {
    let value = initial.get("value").map(model::label).unwrap_or_default();
    if op.value.r#type.as_ref() == "date_absolute" {
        initial
            .get("unixSeconds")
            .and_then(Value::as_i64)
            .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
            .map_or_else(String::new, |t| {
                t.with_timezone(&dates::zone(timezone, op.value.is_date_only != Some(false)))
                    .format(if op.value.is_date_only == Some(false) {
                        "%Y-%m-%dT%H:%M:%S"
                    } else {
                        "%Y-%m-%d"
                    })
                    .to_string()
            })
    } else {
        value
    }
}
pub(super) fn candidate(
    editor: Signal<Option<Editor>>,
    draft: Signal<Value>,
    text_value: Signal<String>,
    timezone: Prop<Option<SharedString>>,
) -> Option<Value> {
    let ed = editor.get()?;
    let kind = &ed.operator.value;
    match kind.r#type.as_ref() {
        "enum" | "enum_list" | "entity_list" | "string_list" | "nested" | "date_range"
        | "custom" => {
            let v = draft.get();
            (v.get("type").and_then(Value::as_str) == Some(kind.r#type.as_ref())).then_some(v)
        }
        _ => model::scalar(
            kind,
            &text_value.get(),
            dates::zone(timezone.get().as_deref(), kind.is_date_only != Some(false)),
        ),
    }
}

pub(super) fn selectors(
    config: Prop<PowerSearchConfig>,
    editor: Signal<Option<Editor>>,
    draft: Signal<Value>,
    text_value: Signal<String>,
    disabled: Prop<bool>,
    save: impl Fn(Editor, Value) + Copy + 'static,
) -> AnyElement {
    let Some(ed) = editor.get() else {
        return view().into_element();
    };
    let select = move |field: PowerSearchField, op: PowerSearchOperator, changed_field: bool| {
        if disabled.get_untracked() {
            return;
        }
        let Some(mut current) = editor.get_untracked() else {
            return;
        };
        let changed = current.field.key != field.key || current.operator.key != op.key;
        if changed_field || current.operator.value.r#type != op.value.r#type {
            draft.set(Value::Null);
            text_value.set(String::new());
        }
        current.field = field;
        current.operator = op;
        if changed && current.operator.value.r#type.as_ref() == "empty" {
            after_answer(move || save(current, json!({"type":"empty"})));
        } else {
            editor.set(Some(current));
        }
    };
    let option = |value: SharedString, title: SharedString| {
        SelectorItem::Option(crate::SelectorOptionData {
            value,
            label: Some(title),
            ..Default::default()
        })
    };
    let fields = config
        .get()
        .fields
        .into_iter()
        .map(|f| option(f.key, f.label))
        .collect::<Vec<_>>();
    let ops = ed
        .field
        .operators
        .iter()
        .map(|op| option(op.key.clone(), op.title()))
        .collect::<Vec<_>>();
    view()
        .gap(px(6.))
        .child(
            crate::components::selector::selector()
                .is_disabled(disabled)
                .label(move || local("Field", "字段"))
                .options(fields)
                .value(Some(ed.field.key.clone()))
                .on_change(Some(SyncCallbackProp::new(
                    move |key: Option<SharedString>| {
                        if let Some(field) = config
                            .get_untracked()
                            .fields
                            .into_iter()
                            .find(|f| Some(&f.key) == key.as_ref())
                            && let Some(op) = field.operator(None).cloned()
                        {
                            select(field, op, true);
                        }
                    },
                ))),
        )
        .child(
            crate::components::selector::selector()
                .is_disabled(disabled)
                .label(move || local("Operator", "运算符"))
                .options(ops)
                .value(Some(ed.operator.key))
                .on_change(Some(SyncCallbackProp::new(
                    move |key: Option<SharedString>| {
                        if let Some(current) = editor.get_untracked()
                            && let Some(op) = current.field.operator(key.as_deref()).cloned()
                        {
                            select(current.field, op, false);
                        }
                    },
                ))),
        )
        .into_element()
}

pub(super) fn value_editor(
    config: Prop<PowerSearchConfig>,
    editor: Signal<Option<Editor>>,
    draft: Signal<Value>,
    text_value: Signal<String>,
    max_operator_menu_items: Prop<u32>,
    timezone: Prop<Option<SharedString>>,
    host: nsh_core::NodeId,
    presentation: crate::PopoverPresentation,
    disabled: Prop<bool>,
    save: impl Fn(Editor, Value) + Copy + 'static,
) -> AnyElement {
    let Some(ed) = editor.get() else {
        return view().into_element();
    };
    let kind = ed.operator.value;
    let tag = kind.r#type.clone();
    let relative = if tag.as_ref() == "date_relative" {
        dates::relative_options(&kind)
    } else {
        vec![]
    };
    let options = kind
        .values
        .unwrap_or_default()
        .into_iter()
        .map(SelectorItem::Option)
        .collect::<Vec<_>>();
    let value = draft
        .get_untracked()
        .get("value")
        .cloned()
        .unwrap_or_default();
    let label = || local("Value", "值");
    match tag.as_ref() {
        "empty" => view().into_element(),
        "nested" => super::nested::group(
            config,
            draft,
            max_operator_menu_items,
            timezone,
            host,
            disabled,
        ),
        "custom" => {
            let Some(renderer) = kind.editor else {
                return view().into_element();
            };
            let change = super::super::callback::UiCommand::new(move |v: Option<SharedString>| {
                if !disabled.get_untracked()
                    && let Some(v) = v
                {
                    draft.set(json!({"type": "custom", "value": v.as_ref()}));
                }
            });
            renderer.render_class_props(
                host,
                "custom-editor".into(),
                move || {
                    let value = draft.with(|v| {
                        if v.get("type")?.as_str()? != "custom" {
                            return None;
                        }
                        Some(v.get("value")?.as_str()?.to_owned().into())
                    });
                    PowerSearchEditorValue::new(
                        value,
                        local("Enter value", "输入值").into(),
                        disabled.get(),
                        change.clone(),
                    )
                },
                &["value", "placeholder", "isDisabled"],
                "onChange",
            )
        }
        "date_range" => range_editor(
            draft,
            dates::zone(timezone.get().as_deref(), true),
            disabled,
        )
        .into_element(),
        "date_relative" => crate::components::selector::selector()
            .is_disabled(disabled)
            .label(label)
            .options(relative)
            .value(move || Some(SharedString::from(text_value.get())).filter(|s| !s.is_empty()))
            .on_change(Some(SyncCallbackProp::new(
                move |v: Option<SharedString>| {
                    text_value.set(v.unwrap_or_default().to_string());
                },
            )))
            .into_element(),
        "string" if kind.search_source.is_some() => {
            let selected = move || {
                let label = text_value.get();
                (!label.is_empty()).then(|| SearchableItem {
                    id: label.clone().into(),
                    label: label.into(),
                    ..Default::default()
                })
            };
            crate::components::typeahead::typeahead()
                .is_disabled(disabled)
                .label(label)
                .is_label_hidden(true)
                .search_source(kind.search_source.unwrap_or_default())
                .value(selected)
                .max_menu_items(max_operator_menu_items)
                .on_change(move |item: &Option<SearchableItem>| {
                    let value = item
                        .as_ref()
                        .map(|v| v.label.to_string())
                        .unwrap_or_default();
                    text_value.set(value.clone());
                    if let Some(ed) = editor.get()
                        && item.is_some()
                    {
                        save(ed, json!({"type":"string","value":value}));
                    }
                })
                .into_element()
        }
        "enum" => crate::components::selector::selector()
            .is_disabled(disabled)
            .label(label)
            .options(options)
            .value(move || {
                draft
                    .get()
                    .get("value")
                    .and_then(Value::as_str)
                    .map(|s| SharedString::from(s.to_owned()))
            })
            .on_change(Some(SyncCallbackProp::new(
                move |v: Option<SharedString>| {
                    if let Some(v) = v {
                        draft.set(json!({"type":"enum","value":v.as_ref()}));
                    }
                },
            )))
            .into_element(),
        "enum_list" => {
            let selected = move || {
                draft
                    .get()
                    .get("value")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|s| SharedString::from(s.to_owned()))
                    .collect::<Vec<_>>()
            };
            let change =
                move |(items, _): (Vec<SharedString>, Option<crate::MultiSelectorChange>)| {
                    let values = items.iter().map(|s| s.as_ref()).collect::<Vec<&str>>();
                    draft.set(json!({"type":"enum_list","value":values}));
                };
            crate::multi_selector()
                .is_disabled(disabled)
                .label(|| local("Values", "值"))
                .options(options)
                .value(selected)
                .on_change(Some(SyncCallbackProp::new(change)))
                .into_element()
        }
        "string_list" | "entity_list" => {
            let strings = tag.as_ref() == "string_list";
            let initial = value
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| {
                    let id = v.as_str().or_else(|| v.get("id").and_then(Value::as_str));
                    let photo = v
                        .get("photo")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty());
                    SearchableItem {
                        auxiliary_data: photo.map(|url| json!({"photo":url}).into()),
                        photo: photo.map(|url| url.to_owned().into()),
                        id: id.unwrap_or_default().to_owned().into(),
                        label: model::label(v).into(),
                        ..Default::default()
                    }
                })
                .collect::<Vec<_>>();
            let selected = signal(initial);
            let create = kind.is_arbitrary_string_allowed == Some(true)
                || (strings && kind.search_source.is_none());
            let change = move |(items, _): (Vec<SearchableItem>, TokenizerChange)| {
                let values = items
                    .iter()
                    .map(|v| {
                        if strings {
                            json!(v.label.as_ref())
                        } else {
                            let mut entity = json!({"id":v.id.as_ref(),"label":v.label.as_ref()});
                            if let Some(photo) = v.photo.as_ref().filter(|p| !p.is_empty()) {
                                entity["photo"] = json!(photo.as_ref());
                            } else if let Some(crate::ChatToolCallData::Json(data)) =
                                &v.auxiliary_data
                                && let Some(photo) = data
                                    .get("photo")
                                    .and_then(Value::as_str)
                                    .filter(|p| !p.is_empty())
                            {
                                entity["photo"] = json!(photo);
                            }
                            entity
                        }
                    })
                    .collect::<Vec<_>>();
                selected.set(items);
                draft.set(json!({"type":tag.as_ref(),"value":values}));
            };
            // The script renderer belongs to the outer PowerSearch JS node.
            // The nested Rust tokenizer has no corresponding script node.
            let render_item = kind.render_item.map(|renderer| {
                crate::ContentRenderer::new(move |item: &SearchableItem| {
                    renderer.render_value(host, format!("entity-option:{}", item.id), item.clone())
                })
            });
            let field_label = ed.field.label;
            crate::tokenizer()
                .is_disabled(disabled)
                .presentation(presentation)
                .is_label_hidden(true)
                .label(move || {
                    if presentation == crate::PopoverPresentation::BottomSheet {
                        field_label.clone()
                    } else {
                        local("Values", "值").into()
                    }
                })
                .value(selected)
                .render_item(render_item)
                .debounce_ms(if kind.search_source.is_some() {
                    150u32
                } else {
                    0
                })
                .search_source(kind.search_source.unwrap_or_default())
                .has_entries_on_focus(true)
                .max_menu_items(max_operator_menu_items)
                .has_create(create)
                .on_change(Some(SyncCallbackProp::new(change)))
                .into_element()
        }
        _ => input()
            .role(AccessibilityRole::Textbox)
            .disabled(disabled)
            .readonly(disabled)
            .label(label)
            .value(move || text_value.get())
            .on_change(move |s: &str| text_value.set(s.to_owned()))
            .into_element(),
    }
}

fn range_editor(draft: Signal<Value>, tz: chrono_tz::Tz, disabled: Prop<bool>) -> impl IntoElement {
    let initial = draft.get_untracked();
    let now = nsh_core::time::unix_ms() / 1000.;
    let initial_day = |which| {
        initial
            .get("value")
            .and_then(|v| v.get(which))
            .and_then(|p| dates::read_range_part(p, now, tz))
            .unwrap_or_default()
    };
    let start = signal(initial_day("start"));
    let end = signal(initial_day("end"));
    let input_day = move |is_start, label: fn() -> &'static str| {
        let day = if is_start { start } else { end };
        input()
            .role(AccessibilityRole::Textbox)
            .disabled(disabled)
            .readonly(disabled)
            .label(label)
            .value(move || day.get())
            .on_change(move |s: &str| {
                day.set(s.to_owned());
                draft.set(
                    dates::range_value(&start.get_untracked(), &end.get_untracked(), tz)
                        .unwrap_or(Value::Null),
                );
            })
    };
    view()
        .gap(px(4.))
        .child(input_day(true, || local("Start date", "开始日期")))
        .child(input_day(false, || local("End date", "结束日期")))
}
