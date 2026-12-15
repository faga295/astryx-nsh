mod fields;
mod focus;
use crate::components::{announcements::Announcements, button::FocusableButton};
use focus::{Focus, Pane, Target};
mod value;
use super::{draft::Draft, *};
use crate::components::field::{FieldLabelIds, FieldParts};
use fields::fields_panel;
use nsh_core::{AccessibilityState, NodeId, element::DialogCloser};
use std::cell::RefCell;
use value::value_panel;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Closed,
    Manage,
    FieldsFromTrigger,
    FieldsFromManage,
}

#[derive(Clone, Copy)]
struct Flow {
    focus: Focus,
    channels: [Announcements; 3],
    confirming: Signal<bool>,
    from_search: Stored<bool>,
    step: Signal<Step>,
    filters: Signal<Draft>,
    editor: Signal<Option<Editor>>,
    value: Signal<Value>,
    text: Signal<String>,
    query: Signal<String>,
    config: Prop<PowerSearchConfig>,
    timezone: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    read_only: Prop<bool>,
}

impl Flow {
    fn active_pane(self) -> Option<Pane> {
        if self.confirming.get() {
            return None;
        }
        [Pane::Value, Pane::Fields, Pane::Manage]
            .into_iter()
            .find(|pane| self.shown(*pane))
    }

    fn announce_message<K: PartialEq + Clone + 'static>(
        self,
        pane: Pane,
        message: impl Fn() -> Option<(K, String)> + 'static,
    ) {
        let current = computed(move || (self.active_pane() == Some(pane)).then(&message).flatten());
        effect(move || {
            if let Some((_, words)) = current.get() {
                let active = Rc::new(std::cell::Cell::new(true));
                let pending = active.clone();
                cleanup(move || active.set(false));
                self.channels[pane as usize].enqueue(crate::components::announcements::Utterance {
                    words,
                    pending: Some(pending),
                });
            }
        });
    }

    fn editable(self) -> bool {
        !self.disabled.get() && !self.read_only.get()
    }

    fn begin_value(
        self,
        field: PowerSearchField,
        operator: PowerSearchOperator,
        original: Option<(usize, PowerSearchFilter)>,
    ) {
        if !self.editable() {
            return;
        }
        let initial = original
            .as_ref()
            .map_or(Value::Null, |(_, f)| f.value.0.clone());
        self.text.set(editor::initial_text(
            &initial,
            &operator,
            self.timezone.get_untracked().as_deref(),
        ));
        self.value.set(initial);
        self.focus_on(Target::Panel(Pane::Value));
        self.editor.set(Some(Editor {
            field,
            operator,
            original,
        }));
    }

    fn manage(self) {
        batch(|| {
            self.step.set(Step::Manage);
            self.editor.set(None);
            self.query.set(String::new());
        });
    }

    fn save(self, ed: Editor, value: Value) {
        self.finish(
            ed.clone(),
            Some(PowerSearchFilter {
                field: ed.field.key,
                operator: ed.operator.key,
                value: PowerSearchFilterValue(value),
                is_read_only: None,
            }),
        );
    }

    fn remove(self, index: usize) {
        let Some(filter) = self.filters.with_untracked(|d| d.rows.get(index).cloned()) else {
            return;
        };
        if !self.editable() || filter.is_read_only == Some(true) {
            return;
        }
        let label = self.config.with_untracked(|c| {
            let field = c.fields.iter().find(|f| f.key == filter.field);
            describe(&filter, field, self.timezone.get_untracked().as_deref())
        });
        self.filters.update(|d| d.remove(index));
        self.manage();
        self.focus_on(Target::Remove(index));
        self.announce_edit(&label, TokenizerChangeType::Remove);
    }

    fn announce_edit(self, label: &str, kind: TokenizerChangeType) {
        self.channels[Pane::Manage as usize]
            .say(crate::components::tokenizer::edit_message(label, kind));
    }

    fn finish(self, ed: Editor, next: Option<PowerSearchFilter>) {
        if !self.editable() || self.step.get_untracked() == Step::Closed {
            return;
        }
        if let (Some((i, _)), None) = (&ed.original, &next) {
            self.remove(*i);
            return;
        }
        let target = match (&ed.original, &next) {
            (Some((i, _)), Some(_)) => Target::Row(*i),
            (None, Some(_)) if self.editor.with_untracked(Option::is_none) => {
                Target::Row(self.filters.with_untracked(|d| d.rows.len()))
            }
            _ => Target::Add,
        };
        self.filters.update(|d| match (ed.original, next) {
            (None, Some(filter)) => d.add(filter),
            (Some((i, _)), Some(filter)) => d.edit(i, filter),
            _ => {}
        });
        self.manage();
        self.focus_on(target);
    }

    fn choose(
        self,
        field: PowerSearchField,
        op: PowerSearchOperator,
        value: Option<Value>,
        suggestion: Option<&str>,
    ) {
        if !self.editable() {
            return;
        }
        let value = value.or_else(|| {
            (field.operators.len() == 1 && op.value.r#type.as_ref() == "empty")
                .then(|| json!({"type":"empty"}))
        });
        if let Some(value) = value {
            let label = suggestion.map_or_else(
                || {
                    format!("{} {}", field.label, op.title())
                        .trim_end()
                        .to_owned()
                },
                str::to_owned,
            );
            self.save(
                Editor {
                    field,
                    operator: op,
                    original: None,
                },
                value,
            );
            self.announce_edit(&label, TokenizerChangeType::Add);
        } else {
            self.begin_value(field, op, None);
        }
    }
}

fn pane(
    flow: Flow,
    pane: Pane,
    title: impl Fn() -> SharedString + Copy + 'static,
    dismiss: impl Fn() + Copy + 'static,
    content: impl Fn() -> AnyElement + 'static,
) -> impl IntoElement {
    let open = move || flow.shown(pane);
    let channel = flow.channels[pane as usize];
    effect(move || {
        if flow.active_pane() != Some(pane) {
            channel.clear();
        }
    });
    let content = Rc::new(content);
    nsh_base::sheet()
        .side(Placement::Bottom)
        .open(move || Some(open()))
        .accessibility_label(move || Some(title()))
        .close_on_swipe(true)
        .on_open_change(move |event: &nsh_base::SheetEvent| {
            if matches!(event, nsh_base::SheetEvent::OpenChange(false, _)) && open() {
                dismiss()
            }
        })
        .popup_style(|s| {
            s.bg(crate::theme::surface())
                .text_color(crate::theme::ambient_foreground())
                .rounded_t(px(16.))
                .h(relative(0.85))
        })
        .child(dynamic(move || {
            flow.pane_mounted(pane);
            let content = content.clone();
            when(open, move || {
                let body = flow
                    .focus
                    .panel_content(pane)
                    .flex_1()
                    .min_h(px(0.))
                    .gap(px(8.))
                    .p(px(16.))
                    .child(
                        text(title)
                            .role(AccessibilityRole::Header)
                            .accessibility_level(2),
                    )
                    .child(content())
                    .child(channel.region());
                flow.wrap_panel(pane, body)
            })
        }))
}

fn describe(
    filter: &PowerSearchFilter,
    field: Option<&PowerSearchField>,
    timezone: Option<&str>,
) -> String {
    let label = field.map_or(&filter.field, |f| &f.label);
    let op = field.and_then(|f| f.operator(Some(&filter.operator)));
    let operator = op.map_or_else(|| filter.operator.clone(), |o| o.title());
    let prefix = format!("{label} {operator}");
    let value =
        op.and_then(|o| token_text::value_text(filter, &o.value, timezone, usize::MAX, None));
    match value {
        Some(value) => format!("{} {value}", prefix.trim_end()),
        None => prefix.trim_end().to_owned(),
    }
}

fn operator_title(field: &PowerSearchField, op: &PowerSearchOperator) -> SharedString {
    format!("{} {}", field.label, op.title())
        .trim_end()
        .to_owned()
        .into()
}

fn edit_title(ed: &Editor, config: &PowerSearchConfig) -> SharedString {
    let field = config.fields.iter().find(|f| f.key == ed.field.key);
    let label = field.map_or(&ed.field.key, |f| &f.label);
    if let Some(field) = field
        && let Some(op) = field.operator(Some(&ed.operator.key))
    {
        return if field.operators.len() > 1 {
            field.label.clone()
        } else {
            operator_title(field, op)
        };
    }
    format!("{} {}", label, ed.operator.key)
        .trim_end()
        .to_owned()
        .into()
}

#[derive(Clone, Copy)]
enum Confirmation {
    Clear,
    Discard,
}

// Use the words the slot renders to name the separate keyboard trigger.
fn named_content(content: AnyElement, name: Signal<String>) -> View {
    let reference = element_ref();
    let read = move || {
        spawn(async move {
            let words = reference.text_content().await;
            name.try_set(words);
        });
    };
    after_answer(read);
    view()
        .element_ref(&reference)
        .on_layout(move |_: &Bounds<Points>| read())
        .child(content)
}

pub(super) fn field(
    props: PowerSearchProps,
    host: NodeId,
    trigger: ElementRef,
    open: Signal<bool>,
    count: result_count::ResultCount,
    return_to_field: impl Fn() + Copy + 'static,
    items: impl Fn() -> Vec<SearchableItem> + Copy + 'static,
    render_token: impl Fn(&SearchableItem) -> AnyElement + Copy + 'static,
    report: impl Fn(Vec<PowerSearchFilter>, PowerSearchChangeType, usize) + Copy + 'static,
) -> AnyElement {
    let flow = Flow {
        focus: Focus::new(return_to_field),
        channels: std::array::from_fn(|_| Announcements::new()),
        confirming: signal(false),
        from_search: stored(false),
        step: signal(Step::Closed),
        filters: signal(Draft::default()),
        editor: signal(None),
        value: signal(Value::Null),
        text: signal(String::new()),
        query: signal(String::new()),
        config: props.config,
        timezone: props.timezone_id,
        disabled: props.is_disabled,
        read_only: props.is_read_only,
    };
    let destination = computed(move || flow.active_pane().map(|pane| flow.channels[pane as usize]));
    count.sheet.set(Some(destination));
    cleanup(move || {
        count.sheet.try_set(None);
    });
    let owner = Owner::current();
    let live = Rc::new(RefCell::new(None::<DialogCloser>));
    let alert = stored(live.clone());
    let retire_alert = move || {
        if let Some(handle) = alert.with(|slot| slot.take()) {
            handle.close();
        }
    };
    cleanup(move || {
        if let Some(handle) = live.take() {
            handle.close()
        }
    });
    let close = move || {
        batch(|| {
            count.returning.set(true);
            retire_alert();
            flow.confirming.set(false);
            flow.step.set(Step::Closed);
            flow.editor.set(None);
        });
        flow.focus_on(Target::Trigger);
    };
    let begin = move || {
        if flow.disabled.get_untracked() || flow.step.get_untracked() != Step::Closed {
            return;
        }
        let rows = props.filters.get_untracked();
        let step = if rows.is_empty() && flow.editable() {
            Step::FieldsFromTrigger
        } else {
            Step::Manage
        };
        batch(|| {
            flow.filters.set(Draft::new(rows));
            flow.query.set(String::new());
            flow.step.set(step);
            open.set(true);
            flow.focus_on(Target::Panel(if step == Step::Manage {
                Pane::Manage
            } else {
                Pane::Fields
            }));
        });
    };
    effect(move || {
        if flow.disabled.get() && open.get_untracked() {
            close()
        }
    });
    let done = move || {
        if flow.step.get_untracked() == Step::Closed {
            return;
        }
        let draft = flow.filters.get_untracked();
        close();
        if flow.editable() {
            draft.replay(props.filters.get_untracked(), report);
        }
    };
    let confirm = move |kind| {
        if alert.with(|slot| slot.borrow().is_some()) {
            return;
        }
        let prompt = match kind {
            Confirmation::Clear => nsh_base::alert_dialog()
                .title(local("Clear all filters?", "清空所有筛选条件？"))
                .description(local(
                    "This removes all editable filters from this search.",
                    "这将移除此搜索的所有可编辑筛选条件。",
                ))
                .cancel("cancel", local("Keep filters", "保留筛选条件"))
                .destructive("confirm", local("Clear filters", "清空筛选条件")),
            Confirmation::Discard => nsh_base::alert_dialog()
                .title(local("Discard changes?", "放弃更改？"))
                .description(local(
                    "Your changes to the filters haven't been applied.",
                    "筛选条件的更改尚未应用。",
                ))
                .cancel("cancel", local("Keep editing", "继续编辑"))
                .destructive("confirm", local("Discard changes", "放弃更改")),
        }
        .close_on_escape(true)
        .show();
        flow.confirming.set(true);
        alert.with(|slot| slot.replace(prompt.closer()));
        owner.run(|| {
            spawn(async move {
                let accepted = prompt
                    .await
                    .is_ok_and(|r| r.action.as_deref() == Some("confirm"));
                if !open.try_get().unwrap_or(false) {
                    return;
                }
                alert.with(|slot| slot.take());
                batch(|| {
                    flow.confirming.set(false);
                    if accepted {
                        match kind {
                            Confirmation::Discard => close(),
                            Confirmation::Clear if flow.editable() => {
                                let changed = flow.filters.with_untracked(|d| {
                                    d.rows.iter().any(|f| f.is_read_only != Some(true))
                                });
                                if changed {
                                    flow.filters.update(Draft::clear_editable);
                                    let kept = flow.filters.with_untracked(|d| !d.rows.is_empty());
                                    flow.channels[Pane::Manage as usize]
                                        .say(clear_message(kept).into());
                                }
                                flow.focus_on(Target::Add);
                            }
                            Confirmation::Clear => {}
                        }
                    } else if matches!(kind, Confirmation::Clear) {
                        flow.focus_on(Target::Clear);
                    }
                });
            })
        });
    };
    let dismiss = move || {
        if flow.filters.with_untracked(Draft::dirty) {
            confirm(Confirmation::Discard)
        } else {
            close()
        }
    };
    let name = move || {
        props
            .label
            .get()
            .unwrap_or_else(|| local("Search", "搜索").into())
    };
    let start_name = signal(String::new());
    let token_names = signal(Vec::<Signal<String>>::new());
    let caption = move || {
        if items().is_empty() {
            props.placeholder.get().unwrap_or_default().to_string()
        } else {
            token_names.with(|names| {
                names
                    .iter()
                    .filter_map(|name| name.try_get())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        }
    };
    let frame = FieldParts {
        form: crate::components::form_layout::defaults(),
        label: Prop::bind(name),
        description: Default::default(),
        hidden: props.is_label_hidden,
        optional: Default::default(),
        required: Default::default(),
        disabled: props.is_disabled,
        help: Default::default(),
        width: Default::default(),
        container_class: Default::default(),
        container_style: Default::default(),
        status: props.status,
        placement: props.status_variant,
    };
    let focus_event = move |handler: Prop<Option<crate::TextEntryHandler>>| {
        if let Some(handler) = handler.get_untracked() {
            let event = crate::TextEntryEvent::snapshot(None, "".into(), None, false, None);
            let sent = handler.call(event);
            spawn(async move {
                let _ = sent.await;
            });
        }
    };
    let field_ref = element_ref();
    field_ref.on_focus_in(move || focus_event(props.on_focus));
    field_ref.on_focus_out(move || focus_event(props.on_blur));
    let trigger_focus = FocusableButton::from_ref(trigger);
    let button = view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .accessibility_state(move || AccessibilityState {
            has_popup: true,
            expanded: Some(flow.step.get() != Step::Closed),
            invalid: frame.invalid(),
            ..Default::default()
        })
        .optional_accessibility_description(move || {
            frame.description(props.disabled_message.get(), false)
        })
        .label(move || {
            [name().to_string(), start_name.get(), caption()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .on_press(begin)
        .min_h(move || props.size.get().height())
        .flex_1()
        .min_w(px(0.))
        .child(when(
            move || items().is_empty(),
            move || text(move || props.placeholder.get().unwrap_or_default()).truncate(),
        ));
    let content = view()
        .role(AccessibilityRole::Group)
        .focusable(false)
        .flex_1()
        .min_w(px(0.))
        .min_h(move || props.size.get().height())
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.))
        .on_press(begin)
        .child(dynamic(move || {
            start_name.set(String::new());
            props
                .start_icon
                .get()
                .map(|icon| named_content(icon.render(host, "sheet-start"), start_name))
        }))
        .child(dynamic(move || {
            let mut names = Vec::new();
            let has_override = props.components.with(|c| c.is_some());
            let tokens = items()
                .into_iter()
                .map(|item| {
                    let name = signal(item.label.to_string());
                    names.push(name);
                    if has_override {
                        named_content(render_token(&item), name).into_element()
                    } else {
                        render_token(&item)
                    }
                })
                .collect::<Vec<_>>();
            token_names.set(names);
            tokens
        }))
        .child(trigger_focus.wrap_trigger(button, move || flow.disabled.get()));
    if props.has_auto_focus.get_untracked() && !flow.disabled.get_untracked() {
        after_answer(move || trigger.focus());
    }
    let manage = pane(
        flow,
        Pane::Manage,
        || local("Filters", "筛选条件").into(),
        move || {
            if flow.step.get_untracked() == Step::Manage && flow.editor.get_untracked().is_none() {
                dismiss()
            }
        },
        move || {
            let add = move || {
                if flow.editable() {
                    flow.query.set(String::new());
                    flow.step.set(Step::FieldsFromManage);
                    flow.focus_on(Target::Panel(Pane::Fields));
                }
            };
            view()
                .flex_1()
                .min_h(px(0.))
                .gap(px(8.))
                .child(when(
                    move || flow.editable() && flow.filters.with(|d| !d.rows.is_empty()),
                    move || {
                        crate::button(move || local("Add filter", "添加筛选条件")).element_ref(&flow.focus.add).on_click(add)
                    },
                ))
                .child(scroll().flex_1().child(dynamic(move || {
                    flow.focus.rows.with(Vec::clear);
                    let rows = flow.filters.with(|d| d.rows.clone());
                    if rows.is_empty() {
                        return view()
                            .child(crate::empty_state(move || if flow.filters.with(Draft::dirty) {
                                local("No filters", "没有筛选条件")
                            } else {local("No filters applied","尚无筛选条件")})
                                .description(move || Some(local("Add a filter to narrow your results and find what you need faster.","添加筛选条件可缩小结果范围，更快找到所需内容。").into()))
                                .heading_level(crate::EmptyStateHeadingLevel::from(4)))
                            .child(when(
                                move || flow.editable(),
                                move || {
                                    crate::button(move || local("Add filter", "添加筛选条件"))
                                        .element_ref(&flow.focus.add).on_click(add)
                                },
                            ))
                            .into_element();
                    }
                    let config = props.config.get();
                    let controls = rows
                        .into_iter()
                        .enumerate()
                        .map(|(i, filter)| {
                            let field = config
                                .fields
                                .iter()
                                .find(|f| f.key == filter.field)
                                .cloned();
                            let op = field
                                .as_ref()
                                .and_then(|f| f.operator(Some(&filter.operator)))
                                .cloned();
                            let field_label = field
                                .as_ref()
                                .map_or_else(|| filter.field.clone(), |f| f.label.clone());
                            let label = describe(&filter, field.as_ref(), props.timezone_id.get().as_deref());
                            let remove_name = format!(
                                "{} {}{}",
                                local("Remove", "移除"),
                                field_label,
                                local(" filter", "筛选条件")
                            );
                            if !flow.editable() || filter.is_read_only == Some(true) {
                                return text(label).into_element();
                            }
                            let row_ref = element_ref();
                            let remove_ref = element_ref();
                            let ordinal = flow.focus.rows.with(|rows| {
                                rows.push((i, row_ref, remove_ref));
                                rows.len() - 1
                            });
                            for target in [row_ref, remove_ref] {
                                flow.recover_on_unmount(target, Pane::Manage, Target::ManageAt(ordinal));
                            }
                            let remove = move || flow.remove(i);
                            view()
                                .flex_row()
                                .gap(px(8.))
                                .child(crate::button(label).element_ref(&row_ref).on_click(move || {
                                    if op
                                        .as_ref()
                                        .is_some_and(|op| op.value.r#type.as_str() == "empty")
                                    {
                                        remove()
                                    } else {
                                        let field =
                                            field.clone().unwrap_or_else(|| PowerSearchField {
                                                key: filter.field.clone(),
                                                label: field_label.clone(),
                                                ..Default::default()
                                            });
                                        let op =
                                            op.clone().unwrap_or_else(|| PowerSearchOperator {
                                                key: filter.operator.clone(),
                                                ..Default::default()
                                            });
                                        flow.begin_value(field, op, Some((i, filter.clone())))
                                    }
                                }))
                                .child(
                                    crate::icon_button(
                                        remove_name,
                                        crate::NodeContent::new(|| {
                                            crate::icon("close").size(crate::IconSize::Sm)
                                        }),
                                    )
                                    .element_ref(&remove_ref)
                                    .on_click(remove),
                                )
                                .into_element()
                        })
                        .collect::<Vec<_>>();
                    view().child(controls).into_element()
                })))
                .child(when(
                    move || {
                        props.has_clear.get()
                            && flow.editable()
                            && flow
                                .filters
                                .with(|d| d.rows.iter().any(|f| f.is_read_only != Some(true)))
                    },
                    move || {
                        flow.recover_on_unmount(flow.focus.clear, Pane::Manage, Target::Add);
                        crate::button(move || local("Clear all", "全部清除"))
                            .element_ref(&flow.focus.clear).on_click(move || confirm(Confirmation::Clear))
                    },
                ))
                .child(when(
                    move || flow.filters.with(|d| !d.rows.is_empty() || d.dirty()),
                    move || crate::button(move || local("Done", "完成")).on_click(done),
                ))
                .into_element()
        },
    );
    let dismiss_fields = move || {
        if flow.editor.get_untracked().is_none() {
            match flow.step.get_untracked() {
                Step::FieldsFromManage => {
                    flow.manage();
                    flow.focus_on(Target::Add);
                }
                Step::FieldsFromTrigger => dismiss(),
                _ => {}
            }
        }
    };
    let fields = pane(
        flow,
        Pane::Fields,
        || local("Add filter", "添加筛选条件").into(),
        dismiss_fields,
        move || {
            fields_panel(
                flow,
                props.config,
                props.max_search_results,
                done,
                dismiss_fields,
            )
        },
    );
    let editor_props = props.clone();
    let edit = pane(
        flow,
        Pane::Value,
        move || {
            flow.editor.with(|ed| {
                ed.as_ref()
                    .map(|ed| props.config.with(|c| edit_title(ed, c)))
                    .unwrap_or_default()
            })
        },
        move || flow.cancel_value(),
        move || value_panel(flow, &editor_props, host),
    );
    let control = view()
        .element_ref(&field_ref)
        .min_w(px(0.))
        .flex_row()
        .items_center()
        .border_1()
        .rounded(px(6.))
        .p(px(4.))
        .border_color(move || frame.status_color())
        .child(content)
        .child(crate::components::chat::slot(
            props.end_content,
            host,
            "sheet-end",
        ))
        .child(dynamic(move || {
            frame.status.get().map(|_| {
                if frame.placement.get() == FieldStatusPlacement::Tooltip
                    && !frame.message().is_empty()
                {
                    frame.indicator()
                } else {
                    view()
                        .role(AccessibilityRole::Group)
                        .focusable(false)
                        .on_press(begin)
                        .child(frame.indicator())
                        .into_element()
                }
            })
        }));
    view()
        .child(frame.wrap(
            control,
            move || trigger_focus.target(flow.disabled.get_untracked()).focus(),
            None,
            FieldLabelIds::default(),
            host,
        ))
        .child(manage)
        .child(fields)
        .child(edit)
        .into_element()
}
