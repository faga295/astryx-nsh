use super::*;

pub(super) fn fields_panel(
    flow: Flow,
    config: Prop<PowerSearchConfig>,
    limit: Prop<u32>,
    done: impl Fn() + Copy + 'static,
    dismiss: impl Fn() + Copy + 'static,
) -> AnyElement {
    let content_search = move || {
        config.with(|c| {
            c.fields
                .iter()
                .find(|f| Some(&f.key) == c.content_search_field_key.as_ref())
                .and_then(|f| f.operator(None))
                .is_some_and(|op| op.value.r#type.as_ref() == "string")
        })
    };
    let content_rows = move |config: &PowerSearchConfig, query: &str| {
        let mut rows = suggestions(config, query);
        rows.truncate(suggestion_limit(query.trim().is_empty(), limit.get()) as usize);
        rows
    };
    let results_ref = element_ref();
    let composing = signal(false);
    flow.bind_content_navigation(move || content_search() && !composing.get());
    let rows = computed(move || {
        let config = config.get();
        let q = flow.query.get();
        let content = content_search();
        if content {
            content_rows(&config, &q)
        } else {
            let query = q.trim().to_lowercase();
            let matches = config.fields.iter().filter(|f| {
                f.label.to_lowercase().contains(&query)
                    || f.typeahead_aliases
                        .iter()
                        .flatten()
                        .any(|a| a.to_lowercase().contains(&query))
            });
            let count = if query.is_empty() {
                usize::MAX
            } else {
                limit.get() as usize
            };
            let filtered = PowerSearchConfig {
                fields: matches.take(count).cloned().collect(),
                ..Default::default()
            };
            suggestions(&filtered, "")
        }
    });
    let has_rows = computed(move || rows.with(|rows| !rows.is_empty()));
    let empty = computed(move || {
        if has_rows.get() || flow.active_pane() != Some(Pane::Fields) {
            return None;
        }
        let query = flow.query.get();
        if query.trim().is_empty() {
            return None;
        }
        let (key, title) = if content_search() {
            (query, local("No results found", "未找到结果"))
        } else {
            (
                query.trim().to_lowercase(),
                local("No filters match your search", "没有匹配的筛选条件"),
            )
        };
        Some((
            key,
            title,
            local("Try a different search.", "请尝试其他搜索词。"),
        ))
    });
    flow.announce_message(Pane::Fields, move || {
        empty
            .get()
            .map(|(key, title, description)| (key, format!("{title} {description}")))
    });
    view()
        .flex_1()
        .min_h(px(0.))
        .gap(px(8.))
        .child(when(
            move || content_search() || config.with(|c| c.fields.len() >= 8),
            move || {
                flow.recover_on_unmount(flow.focus.search, Pane::Fields, Target::Search);
                let focused = signal(false);
                effect(move || {
                    if focused.get() && !composing.get() && !flow.shown(Pane::Value) {
                        on_key_with(
                            "escape",
                            KeyOptions {
                                when: nsh_core::keymap::When::Always,
                                for_focus: true,
                                ..Default::default()
                            },
                            move |_| dismiss(),
                        );
                    }
                });
                input()
                    .element_ref(&flow.focus.search)
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .on_composition_change(move |e: &nsh_core::element::Composition| {
                        composing.set(e.composing)
                    })
                    .disabled(move || !flow.editable())
                    .readonly(move || !flow.editable())
                    .role(move || {
                        if content_search() {
                            AccessibilityRole::Search
                        } else {
                            AccessibilityRole::Textbox
                        }
                    })
                    .accessibility_controls(move || content_search().then_some(results_ref))
                    .label(move || {
                        if content_search() {
                            local("Search", "搜索")
                        } else {
                            local("Search filters", "搜索筛选条件")
                        }
                    })
                    .value(move || flow.query.get())
                    .on_change(move |s: &str| {
                        if flow.editable() {
                            flow.query.set(s.into());
                        }
                    })
                    .on_submit(move |_: &str| {
                        let config = config.get_untracked();
                        if flow.editable()
                            && !composing.get_untracked()
                            && content_search()
                            && let Some(row) = rows.get_untracked().first()
                            && let Some((field, op, value)) = resolve(&config, row)
                        {
                            flow.from_search.replace(true);
                            flow.choose(field, op, value, Some(&row.label));
                        }
                    })
            },
        ))
        .child(
            scroll().flex_1().child(
                view()
                    .element_ref(&results_ref)
                    .role(move || {
                        if content_search() && has_rows.get() {
                            AccessibilityRole::List
                        } else {
                            AccessibilityRole::None
                        }
                    })
                    .optional_label(move || {
                        (content_search() && has_rows.get())
                            .then(|| local("Search results", "搜索结果").into())
                    })
                    .child(dynamic(move || {
                        empty.get().map(|(_, title, description)| {
                            crate::empty_state(title)
                                .description(Some(description.into()))
                                .icon(Some(NodeContent::new(|| {
                                    crate::icon("search")
                                        .size(crate::IconSize::Lg)
                                        .color(crate::IconColor::Secondary)
                                })))
                                .heading_level(crate::EmptyStateHeadingLevel::from(4))
                                .is_compact(true)
                        })
                    }))
                    .child(dynamic(move || {
                        result_lists(flow, &config.get(), rows.get(), content_search())
                    })),
            ),
        )
        .child(when(
            move || flow.step.get() == Step::FieldsFromTrigger,
            move || {
                crate::button(move || local("Done", "完成"))
                    .element_ref(&flow.focus.fields_done)
                    .on_click(done)
            },
        ))
        .into_element()
}

fn result_lists(
    flow: Flow,
    config: &PowerSearchConfig,
    rows: Vec<SearchableItem>,
    content: bool,
) -> AnyElement {
    flow.focus.fields.with(Vec::clear);
    let mut groups: Vec<(SharedString, Vec<AnyElement>)> = vec![];
    for row in rows {
        let Some((field, op, value)) = resolve(config, &row) else {
            continue;
        };
        let label = if content {
            local("Search results", "搜索结果").into()
        } else {
            row.group.unwrap_or_else(|| local("General", "常规").into())
        };
        let row_ref = FocusableButton::new();
        let ordinal = flow.focus.fields.with(|rows| {
            rows.push((field.key.clone(), row_ref));
            rows.len() - 1
        });
        flow.recover_on_unmount(row_ref.target(true), Pane::Fields, Target::FieldAt(ordinal));
        let button = row_ref.wrap(
            crate::button(row.label.clone()),
            move || !flow.editable(),
            move || {
                flow.from_search.replace(content);
                flow.choose(
                    field.clone(),
                    op.clone(),
                    value.clone(),
                    content.then_some(row.label.as_ref()),
                );
            },
        );
        if let Some((_, all)) = groups.iter_mut().find(|(name, _)| name == &label) {
            all.push(button)
        } else {
            groups.push((label, vec![button]))
        }
    }
    let lists = groups
        .into_iter()
        .map(|(name, rows)| {
            if content {
                return view().child(rows).into_element();
            }
            view()
                .gap(px(4.))
                .child(text(name.clone()).role(AccessibilityRole::Header))
                .child(view().role(AccessibilityRole::List).label(name).child(rows))
                .into_element()
        })
        .collect::<Vec<_>>();
    view().child(lists).into_element()
}

fn resolve(
    config: &PowerSearchConfig,
    row: &SearchableItem,
) -> Option<(PowerSearchField, PowerSearchOperator, Option<Value>)> {
    let (key, operator, value) =
        serde_json::from_str::<(String, Option<String>, Option<Value>)>(&row.id).ok()?;
    let field = config.fields.iter().find(|f| f.key.as_str() == key)?;
    Some((
        field.clone(),
        field.operator(operator.as_deref())?.clone(),
        value,
    ))
}
