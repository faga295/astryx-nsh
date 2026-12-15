//! Each row owns its editor state. Only complete groups publish a filter value.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq)]
struct Row {
    key: usize,
    field: SharedString,
    operator: SharedString,
    initial: Value,
}

pub(super) fn group(
    config: Prop<PowerSearchConfig>,
    draft: Signal<Value>,
    limit: Prop<u32>,
    timezone: Prop<Option<SharedString>>,
    host: nsh_core::NodeId,
    disabled: Prop<bool>,
) -> AnyElement {
    let initial = draft.get_untracked();
    let rows: Vec<_> = initial
        .get("value")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(key, entry)| Row {
            key,
            field: entry["field"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
                .into(),
            operator: entry["operator"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
                .into(),
            initial: entry["value"].clone(),
        })
        .collect();
    let next_key = stored(rows.len());
    let rows = signal(rows);
    let answers = signal(BTreeMap::<usize, Value>::new());
    effect(move || {
        let rows = rows.get();
        let values = answers.with(|answers| {
            rows.iter()
                .map(|r| answers.get(&r.key).cloned())
                .collect::<Option<Vec<_>>>()
        });
        let value = values.filter(|values| !values.is_empty()).map_or(
            Value::Null,
            |values| json!({"type":"nested","value":values}),
        );
        draft.set(value);
    });
    let remove = move |key| {
        rows.update(|rows| rows.retain(|r| r.key != key));
        answers.update(|values| {
            values.remove(&key);
        });
    };
    let add = move || {
        let config = config.get_untracked();
        let Some(field) = config.fields.first() else {
            return;
        };
        let key = next_key.get();
        next_key.replace(key + 1);
        rows.update(|rows| {
            rows.push(Row {
                key,
                field: field.key.clone(),
                operator: field
                    .operator(None)
                    .map(|op| op.key.clone())
                    .unwrap_or_default(),
                initial: Value::Null,
            })
        });
    };
    let children = each(
        move || rows.get(),
        |row| row.key,
        move |row, _| {
            let row = row.get_untracked();
            let key = row.key;
            let field = config
                .get_untracked()
                .fields
                .into_iter()
                .find(|field| field.key == row.field);
            let current = field.and_then(|field| {
                let operator = field.operator(Some(&row.operator))?.clone();
                Some(Editor {
                    field,
                    operator,
                    original: None,
                })
            });
            let text = current
                .as_ref()
                .map(|ed| {
                    editor::initial_text(
                        &row.initial,
                        &ed.operator,
                        timezone.get_untracked().as_deref(),
                    )
                })
                .unwrap_or_default();
            let current = signal(current);
            let value = signal(row.initial);
            let input = signal(text);
            effect(move || {
                let answer = current.get().and_then(|ed| {
                    let value = editor::candidate(current, value, input, timezone)?;
                    Some(json!({
                        "field": ed.field.key.as_ref(),
                        "operator": ed.operator.key.as_ref(),
                        "value": value,
                    }))
                });
                answers.update(|all| {
                    if let Some(answer) = answer {
                        all.insert(key, answer);
                    } else {
                        all.remove(&key);
                    }
                });
            });
            let accept = move |ed: Editor, next: Value| {
                input.set(editor::initial_text(
                    &next,
                    &ed.operator,
                    timezone.get_untracked().as_deref(),
                ));
                value.set(next);
                current.set(Some(ed));
            };
            view()
                .gap(px(4.))
                .pl(px(12.))
                .child(dynamic(move || {
                    editor::selectors(config, current, value, input, disabled, false, accept)
                }))
                .child(dynamic(move || {
                    editor::value_editor(
                        config,
                        current,
                        value,
                        input,
                        limit,
                        timezone,
                        host,
                        crate::PopoverPresentation::Adaptive,
                        disabled,
                        false,
                        accept,
                    )
                }))
                .child(
                    crate::button(move || local("Remove filter", "移除筛选条件"))
                        .is_disabled(disabled)
                        .on_click(move || remove(key)),
                )
        },
    );
    view()
        .gap(px(6.))
        .child(children)
        .child(
            crate::button(move || local("+ Add filter", "+ 添加筛选条件"))
                .is_disabled(disabled)
                .on_click(add),
        )
        .into_element()
}
