use super::{PowerSearchConfig, PowerSearchField, PowerSearchOperator, SearchableItem};
use serde_json::{Value, json};
use std::collections::HashSet;

fn item(
    field: &PowerSearchField,
    operator: Option<&PowerSearchOperator>,
    value: Option<Value>,
    label: &str,
) -> SearchableItem {
    SearchableItem {
        id: json!([
            field.key.as_str(),
            operator.map(|op| op.key.as_str()),
            value
        ])
        .to_string()
        .into(),
        label: label.to_owned().into(),
        group: field.group.clone(),
        ..Default::default()
    }
}

fn values(field: &PowerSearchField, op: &PowerSearchOperator, raw: &str) -> Vec<SearchableItem> {
    let kind = op.value.r#type.as_str();
    let choices = match kind {
        "string" | "string_list" => vec![(format!("\"{raw}\""), raw.to_owned())],
        "enum" | "enum_list" => {
            let needle = raw.to_lowercase();
            let mut labels = HashSet::new();
            op.value
                .values
                .iter()
                .flatten()
                .filter_map(|option| {
                    let title = option.title();
                    (title.to_lowercase().contains(&needle) && labels.insert(title.clone()))
                        .then(|| (title.to_string(), option.value.to_string()))
                })
                .collect()
        }
        _ => return vec![],
    };
    choices
        .into_iter()
        .map(|(label, value)| {
            let value = if matches!(kind, "enum_list" | "string_list") {
                json!([value])
            } else {
                json!(value)
            };
            item(
                field,
                Some(op),
                Some(json!({"type":kind,"value":value})),
                &format!("{} {} {label}", field.label, op.title()),
            )
        })
        .collect()
}

pub(super) fn suggestions(config: &PowerSearchConfig, query: &str) -> Vec<SearchableItem> {
    let lower = query.trim().to_lowercase();
    if lower.is_empty() {
        let mut groups: Vec<Option<&str>> = vec![None];
        for f in &config.fields {
            let group = f.group.as_deref();
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
        return groups
            .into_iter()
            .flat_map(|group| {
                config
                    .fields
                    .iter()
                    .filter(move |f| f.group.as_deref() == group)
                    .map(|f| item(f, None, None, &f.label))
            })
            .collect();
    }
    let mut names = vec![];
    let mut matches = vec![];
    let mut exact = false;
    for f in &config.fields {
        let label = f.label.to_lowercase();
        let permitted =
            lower.encode_utf16().count() >= f.typeahead_min_query_length.unwrap_or(0) as usize;
        exact |= label == lower;
        if permitted
            && (label.contains(&lower)
                || f.typeahead_aliases
                    .iter()
                    .flatten()
                    .any(|alias| alias.to_lowercase().contains(&lower)))
        {
            names.push(item(f, None, None, &f.label));
        }
        let mut explicit = vec![];
        for op in &f.operators {
            let title = format!("{} {}", f.label, op.title());
            let combined = title.to_lowercase();
            exact |= combined == lower;
            if permitted && combined.contains(&lower) {
                names.push(item(f, Some(op), None, &title));
            }
            if f.is_value_match_allowed != Some(false)
                && let Some(raw) = split_prefix(query, &combined)
            {
                explicit.extend(values(f, op, raw));
            }
        }
        if f.is_value_match_allowed == Some(false) {
            continue;
        }
        if explicit.is_empty()
            && let Some(raw) = split_prefix(query, &label)
            && !f
                .operators
                .iter()
                .any(|op| op.title().to_lowercase().starts_with(&raw.to_lowercase()))
        {
            for op in &f.operators {
                matches.extend(values(f, op, raw));
            }
        } else {
            matches.extend(explicit);
        }
    }
    if !exact
        && let Some(field) = config
            .fields
            .iter()
            .find(|f| Some(&f.key) == config.content_search_field_key.as_ref())
        && let Some(op) = field.operator(None)
    {
        names.insert(
            0,
            item(
                field,
                Some(op),
                Some(json!({"type":"string","value":query})),
                &format!("\"{query}\""),
            ),
        );
    }
    names.extend(matches);
    names
}

// Compare the folded prefix while slicing at a boundary in the original query.
fn split_prefix<'a>(query: &'a str, prefix: &str) -> Option<&'a str> {
    let query = query.trim_start();
    query.match_indices(' ').find_map(|(i, _)| {
        let value = &query[i + 1..];
        (query[..i].to_lowercase() == prefix && !value.trim().is_empty()).then_some(value)
    })
}
