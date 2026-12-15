use super::*;

fn cancel(flow: Flow) -> impl IntoElement {
    crate::button(move || local("Cancel", "取消"))
        .element_ref(&flow.focus.cancel)
        .on_click(move || flow.cancel_value())
}

pub(super) fn value_panel(flow: Flow, props: &PowerSearchProps, host: NodeId) -> AnyElement {
    let props = props.clone();
    let available = computed(move || {
        flow.editor.with(|ed| {
            ed.as_ref().is_some_and(|ed| {
                props.config.with(|c| {
                    c.fields
                        .iter()
                        .find(|f| f.key == ed.field.key)
                        .and_then(|f| f.operator(Some(&ed.operator.key)))
                        .is_some()
                })
            })
        })
    });
    let unavailable_message = || local("This filter is no longer available", "此筛选条件已不可用");
    flow.announce_message(Pane::Value, move || {
        if available.get() {
            return None;
        }
        let ed = flow.editor.get()?;
        Some((
            (ed.field.key, ed.operator.key),
            unavailable_message().to_owned(),
        ))
    });
    let was_available = stored(available.get_untracked());
    effect(move || {
        let now = available.get();
        if was_available.replace(now) && !now && flow.editor.with_untracked(Option::is_some) {
            flow.focus_on(Target::Cancel);
        }
    });
    dynamic(move || {
        if available.get() {
            available_panel(flow, &props, host)
        } else {
            view()
                .flex_1()
                .child(text(unavailable_message))
                .child(cancel(flow))
                .into_element()
        }
    })
    .into_element()
}

fn choices(flow: Flow, ed: &Editor) -> Option<AnyElement> {
    let kind = &ed.operator.value;
    let ty = kind.r#type.as_str();
    let options = match ty {
        "enum" | "enum_list" => kind.values.clone().unwrap_or_default(),
        "date_relative" => dates::relative_options(kind)
            .into_iter()
            .filter_map(|v| match v {
                SelectorItem::Option(o) => Some(o),
                _ => None,
            })
            .collect(),
        _ => return None,
    };
    if ty == "enum_list" {
        let rows = options
            .into_iter()
            .map(|o| {
                let label = o.title();
                let key = o.value;
                let checked_key = key.clone();
                crate::checkbox(label)
                    .checked(move || {
                        flow.value.with(|v| {
                            v["value"].as_array().is_some_and(|a| {
                                a.iter().any(|v| v.as_str() == Some(checked_key.as_str()))
                            })
                        })
                    })
                    .disabled(move || !flow.editable())
                    .on_change(move |enabled: &bool| {
                        if !flow.editable() {
                            return;
                        }
                        let mut values = flow
                            .value
                            .with(|v| v["value"].as_array().cloned().unwrap_or_default());
                        values.retain(|v| v.as_str() != Some(key.as_str()));
                        if *enabled {
                            values.push(json!(key.as_str()));
                        }
                        flow.value.set(json!({"type":"enum_list","value":values}));
                    })
            })
            .collect::<Vec<_>>();
        return Some(
            view()
                .role(AccessibilityRole::Group)
                .label(ed.field.label.clone())
                .child(rows)
                .into_element(),
        );
    }
    let relative = ty == "date_relative";
    let rows = options
        .into_iter()
        .map(|o| {
            crate::components::radio_list::radio_list_item()
                .label(NodeContent::from(o.title()))
                .value(o.value)
        })
        .collect::<Vec<_>>();
    Some(
        crate::components::radio_list::radio_list()
            .label(ed.field.label.clone())
            .is_label_hidden(true)
            .is_disabled(move || !flow.editable())
            .value(move || {
                if relative {
                    flow.text.get().into()
                } else {
                    flow.value.with(|v| {
                        SharedString::from(v["value"].as_str().unwrap_or_default().to_owned())
                    })
                }
            })
            .on_change(move |key: &SharedString| {
                if relative {
                    flow.text.set(key.to_string());
                } else {
                    flow.value.set(json!({"type":"enum","value":key.as_str()}));
                }
            })
            .child(rows)
            .into_element(),
    )
}
fn available_panel(flow: Flow, props: &PowerSearchProps, host: NodeId) -> AnyElement {
    let config = props.config;
    let components = props.components;
    let save_label = props.popover_save_button_label;
    let limit = props.max_operator_menu_items;
    let candidate = move || editor::candidate(flow.editor, flow.value, flow.text, flow.timezone);
    let options = dynamic(move || {
        let Some(ed) = flow.editor.get() else {
            return view().into_element();
        };
        if ed.field.operators.len() < 2 {
            return view().into_element();
        }
        let active = ed.operator.key.clone();
        let options = ed
            .field
            .operators
            .iter()
            .map(|op| {
                crate::components::radio_list::radio_list_item()
                    .value(op.key.clone())
                    .label(NodeContent::from(operator_title(&ed.field, op)))
            })
            .collect::<Vec<_>>();
        crate::components::radio_list::radio_list()
            .label(move || local("Operator", "运算符"))
            .is_disabled(move || !flow.editable())
            .value(active)
            .on_change(move |key: &SharedString| {
                if !flow.editable() {
                    return;
                }
                let Some(mut ed) = flow.editor.get_untracked() else {
                    return;
                };
                let Some(op) = ed.field.operator(Some(key)).cloned() else {
                    return;
                };
                if op.value.r#type != ed.operator.value.r#type {
                    flow.value.set(Value::Null);
                    flow.text.set(String::new());
                }
                ed.operator = op;
                flow.editor.set(Some(ed));
            })
            .child(options)
            .into_element()
    });
    let body = dynamic(move || {
        let Some(ed) = flow.editor.get() else {
            return view().into_element();
        };
        if let Some(render) = components.with(|all| {
            all.as_ref()?
                .0
                .get(ed.operator.value.r#type.as_str())?
                .editor
                .clone()
        }) {
            let original = ed.original.as_ref().map(|(_, f)| f);
            let target = ed
                .original
                .as_ref()
                .map(|(index, _)| format!("edit:{index}"))
                .unwrap_or_else(|| "create".to_owned());
            return render.render_observed(
                host,
                format!("sheet-override:{}:{}:{target}", ed.field.key, ed.operator.key),
                PowerSearchEditorProps {
                    config: config.get(),
                    filter: PowerSearchPartialFilter {
                        field: ed.field.key,
                        operator: Some(ed.operator.key),
                        value: original.map(|f| f.value.clone()),
                    },
                    mode: if original.is_some() {
                        PowerSearchEditorMode::Edit
                    } else {
                        PowerSearchEditorMode::Create
                    },
                    on_save: PowerSearchSave::new(move |filter| {
                        if let Some(ed) = flow.editor.get_untracked() {
                            flow.finish(ed, filter)
                        }
                    }),
                    on_cancel: crate::UiAction::new(move || flow.cancel_value()),
                    save_button_label: save_label.get(),
                    is_read_only: flow.read_only.get(),
                    timezone_id: flow.timezone.get(),
                },
            );
        }
        let kind = &ed.operator.value;
        let range = kind.r#type.as_str() == "date_range";
        if range || (kind.r#type.as_str() == "date_absolute" && kind.is_date_only != Some(false)) {
            let tz = dates::zone(flow.timezone.get().as_deref(), true);
            let date = if range {
                let value = flow.value.get_untracked();
                let now = nsh_core::time::unix_ms() / 1000.;
                let day = |key: &str| {
                    dates::read_range_part(&value["value"][key], now, tz)?
                        .parse()
                        .ok()
                };
                nsh_base::Date::Range(day("start"), day("end"))
            } else {
                nsh_base::Date::Single(flow.text.get_untracked().parse().ok())
            };
            return nsh_base::calendar()
                .range(range)
                .disabled_matcher(move || {
                    (!flow.editable()).then(|| nsh_base::Matcher::range(None, None))
                })
                .default_value(date)
                .on_change(move |date: &nsh_base::Date| {
                    if !flow.editable() {
                        return;
                    }
                    match date {
                        nsh_base::Date::Range(Some(start), Some(end)) => flow.value.set(
                            dates::range_value(&start.to_string(), &end.to_string(), tz)
                                .unwrap_or_default(),
                        ),
                        nsh_base::Date::Single(Some(day)) => flow.text.set(day.to_string()),
                        _ => {}
                    }
                })
                .into_element();
        }
        if let Some(control) = choices(flow, &ed) {
            return control;
        }
        editor::value_editor(
            config,
            flow.editor,
            flow.value,
            flow.text,
            limit,
            flow.timezone,
            host,
            crate::PopoverPresentation::BottomSheet,
            Prop::bind(move || !flow.editable()),
            false,
            move |_, value| flow.value.set(value),
        )
    });
    let custom = move || {
        flow.editor.with(|ed| {
            ed.as_ref().is_some_and(|ed| {
                components.with(|all| {
                    all.as_ref()
                        .and_then(|a| a.0.get(ed.operator.value.r#type.as_str()))
                        .is_some_and(|x| x.editor.is_some())
                })
            })
        })
    };
    view()
        .flex_1()
        .min_h(px(0.))
        .child(
            scroll()
                .flex_1()
                .child(view().gap(px(8.)).child(options).child(body)),
        )
        .child(when(move || !custom(), move || cancel(flow)))
        .child(when(
            move || !custom() && flow.editable(),
            move || {
                crate::button(move || {
                    save_label.get().unwrap_or_else(|| {
                        if flow
                            .editor
                            .with(|ed| ed.as_ref().is_some_and(|e| e.original.is_some()))
                        {
                            local("Apply", "应用").into()
                        } else {
                            local("Add filter", "添加筛选条件").into()
                        }
                    })
                })
                .is_disabled(move || !flow.editable() || candidate().is_none())
                .on_click(move || {
                    if let (Some(ed), Some(value)) = (flow.editor.get_untracked(), candidate()) {
                        flow.save(ed, value)
                    }
                })
            },
        ))
        .into_element()
}
