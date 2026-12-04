//! The sheet edits a snapshot. A single net change is reported on Save.
use super::*;
use crate::components::announcements::{Announcements, Utterance};
use crate::components::button::FocusableButton;
use crate::{components::search_source::SearchUpdates, theme};
use nsh_core::WebElement;

#[derive(Clone, Debug, Default, PartialEq)]
struct Draft {
    original: Vec<SearchableItem>,
    items: Vec<SearchableItem>,
    last: Option<(TokenizerChangeType, SearchableItem)>,
}

fn contains(items: &[SearchableItem], id: &SharedString) -> bool {
    items.iter().any(|item| item.id == *id)
}

impl Draft {
    fn new(items: Vec<SearchableItem>) -> Self {
        Self {
            original: items.clone(),
            items,
            last: None,
        }
    }

    fn edit(&mut self, item: SearchableItem, kind: TokenizerChangeType) {
        if kind == TokenizerChangeType::Remove {
            self.items.retain(|v| v.id != item.id);
        } else {
            self.items.push(item.clone());
        }
        self.last = Some((kind, item));
    }

    fn change(&self) -> Option<(TokenizerChangeType, SearchableItem)> {
        use TokenizerChangeType::*;
        if let Some((kind, item)) = &self.last {
            let before = contains(&self.original, &item.id);
            let after = contains(&self.items, &item.id);
            if before != after && (*kind == Remove) == before {
                return self.last.clone();
            }
        }
        let removed = self.original.iter().find(|v| !contains(&self.items, &v.id));
        let added = self.items.iter().find(|v| !contains(&self.original, &v.id));
        if matches!(self.last, Some((Remove, _)))
            && let Some(item) = removed
        {
            return Some((Remove, item.clone()));
        }
        added
            .map(|v| (Add, v.clone()))
            .or_else(|| removed.map(|v| (Remove, v.clone())))
    }

    fn rows(&self, results: Vec<SearchableItem>, query: &str) -> Vec<SearchableItem> {
        let q = query.trim().to_lowercase();
        let matches = |item: &&SearchableItem| item.label.to_lowercase().contains(&q);
        let mut leading: Vec<_> = self.original.iter().filter(matches).cloned().collect();
        let missing = self
            .items
            .iter()
            .filter(matches)
            .filter(|v| !contains(&leading, &v.id) && !contains(&results, &v.id))
            .cloned()
            .collect::<Vec<_>>();
        let rest = results
            .into_iter()
            .filter(|v| !contains(&leading, &v.id))
            .collect::<Vec<_>>();
        leading.extend(missing);
        leading.extend(rest);
        leading
    }
}

struct SheetSearch {
    rows: Signal<Vec<SearchableItem>>,
    pending: Signal<bool>,
    eligible: Memo<bool>,
    /// IDs beyond maxMenuItems for the last completed typed request.
    settled: Signal<Option<Vec<SharedString>>>,
}

/// Keep the previous answer visible during a new request. Only the source actually
/// asked to search owns cancellation; a superseded debounce has nothing to cancel.
fn search_rows(
    props: &TokenizerProps,
    query: Signal<SharedString>,
    open: Signal<bool>,
    announcements: Announcements,
) -> SheetSearch {
    let rows = signal(Vec::new());
    let pending = signal(false);
    let settled = signal(None);
    let source = props.search_source;
    let min = props.min_query_length;
    let limit = props.max_menu_items;
    let delay = props.debounce_ms;
    let eligible = computed(move || {
        query.with(|q| q.trim().is_empty() || q.trim().encode_utf16().count() >= min.get() as usize)
    });
    effect(move || {
        settled.set(None);
        if !open.get() || !eligible.get() {
            rows.set(vec![]);
            pending.set(false);
            return;
        }
        let q = query.get();
        let bootstrap = q.trim().is_empty();
        let wait = delay.get();
        let cap = limit.get() as usize;
        pending.set(true);
        let alive = Rc::new(std::cell::Cell::new(true));
        let cancel = Rc::new(std::cell::RefCell::new(None::<crate::CallbackProp<(), ()>>));
        let active = alive.clone();
        let request = cancel.clone();
        cleanup(move || {
            active.set(false);
            if let Some(cancel) = request.borrow_mut().take() {
                let job = cancel.call(());
                spawn(async move {
                    let _ = job.await;
                });
            }
        });
        // An immediate answer settles before the next frame and never announces Loading.
        let current = alive.clone();
        spawn(async move {
            next_frame().await;
            if current.get() && pending.get_untracked() {
                announcements.enqueue(Utterance {
                    words: local("Loading", "加载中").into(),
                    pending: Some(current),
                });
            }
        });
        spawn(async move {
            if !bootstrap && wait > 0 {
                nsh_core::element::timer(std::time::Duration::from_millis(wait.into())).await;
            }
            if !alive.get() {
                return;
            }
            let src = source.get_untracked();
            *cancel.borrow_mut() = src.cancel.clone();
            let reply = if bootstrap {
                src.bootstrap.call(()).await
            } else {
                src.search.call((q, SearchUpdates::new(|_| {}))).await
            };
            cancel.borrow_mut().take();
            if alive.replace(false) {
                let mut reply = reply.unwrap_or_default();
                let hidden = reply
                    .drain(cap.min(reply.len())..)
                    .map(|item| item.id)
                    .collect();

                rows.set(reply);
                pending.set(false);
                if !bootstrap {
                    settled.set(Some(hidden));
                }
            }
        });
    });
    SheetSearch {
        rows,
        pending,
        eligible,
        settled,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Confirmation {
    Clear,
    Discard,
}

fn footer_action(
    label: impl Fn() -> &'static str + Copy + 'static,
    variant: crate::ButtonVariant,
    target: FocusableButton,
    reason: impl Fn() -> Option<SharedString> + Copy + 'static,
    activate: impl Fn() + Copy + 'static,
) -> AnyElement {
    let reason = computed(reason);
    let disabled = move || reason.with(Option::is_some);
    let button = crate::button(label)
        .variant(variant)
        .size(ButtonSize::Lg)
        .tooltip(move || reason.get());
    target.wrap(button, disabled, activate)
}

pub(super) fn control(
    props: TokenizerProps,
    cx: Scope<TokenizerEvent>,
    trigger: ElementRef,
    open: Signal<bool>,
    query: Signal<SharedString>,
    set_query: impl Fn(SharedString) + Copy + 'static,
    restore_focus: impl Fn() + Copy + 'static,
    token: impl Fn(SearchableItem) -> AnyElement + Copy + 'static,
) -> AnyElement {
    let field = props.field();
    let draft = signal(Draft::default());
    let search = element_ref();
    let panel = element_ref();
    let clear = FocusableButton::new();
    let save_focus = FocusableButton::new();
    let web = os() == nsh_core::platform::Os::Web;
    let focus_panel = move || {
        if web {
            panel.set_accessibility_focus();
        } else {
            panel.focus();
        }
    };
    let host = cx.__host();
    let announcements = Announcements::new();
    let SheetSearch {
        rows: results,
        pending,
        eligible,
        settled,
    } = search_rows(&props, query, open, announcements);
    let empty_content = element_ref();
    let rows = computed(move || draft.with(|d| d.rows(results.get(), &query.get())));
    let max = props.max_entries;
    let full = move || {
        max.get()
            .is_some_and(|m| draft.with(|d| d.items.len() >= m as usize))
    };
    let over = move || {
        max.get()
            .is_some_and(|m| draft.with(|d| d.items.len() > m as usize))
    };
    // The system alert can outlive the reactive owner on a presentation swap.
    let live_alert = Rc::new(std::cell::RefCell::new(
        None::<nsh_core::element::DialogCloser>,
    ));
    let closer = stored(live_alert.clone());
    let confirmation = signal(None);
    let retire_confirmation = move || {
        confirmation.set(None);
        if let Some(dialog) = closer.with(|slot| slot.take()) {
            dialog.close();
        }
    };
    cleanup(move || {
        if let Some(dialog) = live_alert.take() {
            dialog.close();
        }
    });
    let close = move || {
        open.set(false);
        set_query("".into());
        restore_focus();
    };
    let begin = move || {
        if !props.is_disabled.get_untracked() && !open.get_untracked() {
            announcements.clear();
            draft.set(Draft::new(props.value.get_untracked()));
            open.set(true);
            after_answer(focus_panel);
        }
    };
    effect(move || {
        if props.is_disabled.get() && open.get_untracked() {
            retire_confirmation();
            open.set(false);
            restore_focus();
        }
    });
    let owner = Owner::current();
    let save = move || {
        if over() {
            return;
        }
        let draft = draft.get_untracked();
        if let Some((kind, item)) = draft.change()
            && let Some(handler) = props.on_change.get_untracked()
        {
            let job = handler.call((
                draft.items,
                TokenizerChange {
                    r#type: kind,
                    item: Some(item),
                },
            ));
            owner.run(|| {
                spawn(async move {
                    if let Err(e) = job.await {
                        eprintln!("Tokenizer onChange: {e}");
                    }
                })
            });
        }
        close();
    };
    let confirm = move |kind| {
        if confirmation.get_untracked().is_some() {
            return;
        }
        confirmation.set(Some(kind));
        let name = field.label.get_untracked();
        let alert = match kind {
            Confirmation::Discard => nsh_base::alert_dialog()
                .title(local("Discard changes?", "放弃更改？"))
                .description(format!(
                    "{}{}{}",
                    local("Your changes to ", "对 "),
                    name,
                    local(" haven't been saved.", " 的更改尚未保存。")
                ))
                .cancel("cancel", local("Keep editing", "继续编辑"))
                .destructive("confirm", local("Discard changes", "放弃更改")),
            Confirmation::Clear => nsh_base::alert_dialog()
                .title(local("Clear all selected items?", "清除所有已选项？"))
                .description(format!(
                    "{}{}{}",
                    local("This removes all selected items from ", "这将清除 "),
                    name,
                    local(".", " 的所有已选项。")
                ))
                .cancel("cancel", local("Cancel", "取消"))
                .destructive("confirm", local("Clear selection", "清除选择")),
        }
        .close_on_escape(true);
        let answer = alert.show();
        closer.with(|slot| slot.replace(answer.closer()));
        owner.run(|| {
            spawn(async move {
                let confirmed = answer
                    .await
                    .is_ok_and(|r| r.action.as_deref() == Some("confirm"));
                if !open.try_get().unwrap_or(false) {
                    return;
                }
                closer.with(|slot| slot.take());
                confirmation.set(None);
                match kind {
                    Confirmation::Discard if confirmed => close(),
                    Confirmation::Discard => after_answer(move || search.focus()),
                    Confirmation::Clear => {
                        if confirmed {
                            draft.update(|d| {
                                if let Some(last) = d.items.last().cloned() {
                                    d.last = Some((TokenizerChangeType::Remove, last));
                                    d.items.clear();
                                }
                            });
                            announcements.say(local("All items removed", "已移除全部项").into());
                        }
                        after_answer(move || {
                            clear
                                .target(draft.with_untracked(|d| d.items.is_empty()))
                                .focus()
                        });
                    }
                }
            })
        });
    };
    let dismiss = move || {
        if draft.with_untracked(|d| d.change().is_some()) {
            confirm(Confirmation::Discard);
        } else {
            close();
        }
    };
    let editing = signal(false);
    effect(move || {
        if open.get() && editing.get() && confirmation.get().is_none() {
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| dismiss(),
            );
        }
    });
    let create = computed(move || {
        let q: SharedString = query.get().trim().to_owned().into();
        if !props.has_create.get() || q.is_empty() || pending.get() || full() {
            return None;
        }
        let lower = q.to_lowercase();
        let exists = draft.with(|d| {
            contains(&d.items, &q) || d.items.iter().any(|v| v.label.to_lowercase() == lower)
        }) || results.with(|r| r.iter().any(|v| v.label.to_lowercase() == lower));
        (!exists).then_some(q)
    });
    let empty_description = || local("Try a different search.", "请尝试其他搜索词。");
    let is_empty = move || {
        !pending.get()
            && eligible.get()
            && !query.with(|v| v.trim().is_empty())
            && rows.with(Vec::is_empty)
            && create.get().is_none()
    };
    effect(move || {
        // Subscribe only to settlement. Checking or unchecking a row does not finish another search.
        let Some(hidden) = settled.get() else {
            return;
        };
        if !open.get_untracked() || confirmation.get_untracked().is_some() {
            return;
        }
        let visible = rows.get_untracked();
        let count = visible.len() + usize::from(create.get_untracked().is_some());
        if count > 0 {
            let listed: std::collections::HashSet<_> =
                visible.iter().map(|item| &item.id).collect();
            let total = count + hidden.iter().filter(|id| !listed.contains(id)).count();
            announcements.say(format!(
                "{}{}",
                total,
                if total == 1 {
                    local(" result", " 个结果")
                } else {
                    local(" results", " 个结果")
                }
            ));
        } else {
            let empty = props.empty_search_text.get_untracked();
            match empty {
                None | Some(NodeContent::Text(_)) => {
                    let title = empty.map_or_else(
                        || local("No results found", "未找到结果").to_owned(),
                        |n| n.plain_text(),
                    );
                    announcements.say(format!("{} {}", title, empty_description()));
                }
                Some(_) => {
                    // Projected JSX has its words only once the empty view has mounted.
                    after_answer(move || {
                        let answer = empty_content.text_content();
                        spawn(async move {
                            let words = answer.await;
                            if is_empty()
                                && open.get_untracked()
                                && confirmation.get_untracked().is_none()
                            {
                                announcements.say(words);
                            }
                        });
                    });
                }
            }
        }
    });
    let edit = move |item: SearchableItem, kind| {
        announcements.say(edit_message(&item.label, kind));
        draft.update(|d| d.edit(item, kind));
    };
    const BATCH: usize = 50;
    let count = signal(BATCH);
    let last_height = stored(None::<Points>);
    effect(move || {
        let _ = (open.get(), query.get());
        count.set(BATCH);
        last_height.replace(None);
    });
    let more = move || count.update(|n| *n = (*n + BATCH).min(rows.with_untracked(Vec::len)));
    let focused_row = stored(None::<SharedString>);
    effect(move || {
        if open.get() && confirmation.get().is_none() && !pending.get() {
            let removed = rows.with(|rows| {
                focused_row.with(|id| id.as_ref().is_some_and(|id| !contains(rows, id)))
            });
            if removed {
                focused_row.replace(None);
                search.focus();
            }
        } else if !open.get_untracked() {
            focused_row.replace(None);
        }
    });
    let choices = move || {
        each(
            move || rows.with(|r| r.iter().take(count.get()).cloned().collect::<Vec<_>>()),
            |item| item.id.clone(),
            move |item, index| {
                let chosen = move || draft.with(|d| contains(&d.items, &item.get().id));
                let inert = move || !chosen() && full();
                let row_target = element_ref();
                let on_focus = move || {
                    focused_row.replace(Some(item.get_untracked().id));
                    if index.get_untracked() + 1 == count.get_untracked()
                        && count.get_untracked() < rows.with_untracked(Vec::len)
                    {
                        more();
                    }
                };
                let on_blur = move || {
                    focused_row.with(|id| {
                        if id.as_ref() == Some(&item.get_untracked().id) {
                            *id = None;
                        }
                    });
                };
                let row = view()
                    .element_ref(&row_target)
                    .role(AccessibilityRole::Checkbox)
                    .focusable(true)
                    .on_focus(on_focus)
                    .on_blur(on_blur)
                    .label(move || item.get().label)
                    .accessibility_state(move || AccessibilityState {
                        checked: Some(if chosen() {
                            nsh_core::Checked::True
                        } else {
                            nsh_core::Checked::False
                        }),
                        ..Default::default()
                    })
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .min_h(px(44.))
                    .py(px(8.))
                    .px(px(4.))
                    .style_with(move |style| {
                        style.cursor(if inert() {
                            Cursor::Default
                        } else {
                            Cursor::Pointer
                        })
                    })
                    .on_press(move || {
                        if !inert() {
                            let kind = if chosen() {
                                TokenizerChangeType::Remove
                            } else {
                                TokenizerChangeType::Add
                            };
                            edit(item.get_untracked(), kind);
                        }
                    })
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.))
                            .child(crate::text(move || item.get().label)),
                    )
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .size(px(24.))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(move || {
                                if chosen() {
                                    theme::accent()
                                } else {
                                    theme::border()
                                }
                            })
                            .bg(move || {
                                if chosen() {
                                    theme::accent()
                                } else if inert() {
                                    theme::adaptive(
                                        "astryx-background-muted",
                                        AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
                                    )
                                } else {
                                    theme::surface()
                                }
                            })
                            .opacity(move || if inert() { 0.5_f32 } else { 1. })
                            .child(when(chosen, || {
                                crate::components::checkbox::checkmark(|| px(14.))
                            })),
                    );
                let item = view().web_element(WebElement::Li);
                if os() == nsh_core::platform::Os::Web {
                    // The checkbox inherits the list item's disabled state and keeps its Tab stop.
                    item.disabled(inert).child(row)
                } else if os() == nsh_core::platform::Os::MacOs {
                    // AppKit skips disabled controls in the key loop. Stop on the list item
                    // and send accessibility focus to its disabled checkbox.
                    item.focusable(inert)
                        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                        .on_focus(move || {
                            on_focus();
                            row_target.set_accessibility_focus();
                        })
                        .on_blur(on_blur)
                        .child(row.disabled(inert))
                } else {
                    item.child(row.disabled(inert))
                }
            },
        )
    };
    let options = move || {
        let drag_start = stored(None::<(u32, Points)>);
        let results_scroll = scroll();
        let results_scroll = if os() == nsh_core::platform::Os::Web {
            // While typing, let the browser scroll the results. The host otherwise picks
            // the surrounding sheet's pan, which blurs the input on any six-point move.
            results_scroll
                .pan_enabled(editing)
                .pan_activation(
                    nsh_core::PanActivation::default()
                        .active_offset_x(px(0.))
                        .fail_offset_x(px(0.))
                        .fail_offset_y(px(0.)),
                )
                .on_pan_start(|_: &nsh_core::element::PanEvent| {})
        } else {
            results_scroll
        };
        results_scroll
            .max_h(move || px(window().height.0 * 0.48))
            .min_h(px(0.))
            .keyboard_taps(KeyboardTaps::Handled)
            .on_touch(move |event: &nsh_core::TouchEvent| {
                use nsh_core::{PointerType, TouchPhase};
                let [finger] = event.points.as_slice() else {
                    drag_start.replace(None);
                    return;
                };
                match (event.phase, finger.pointer_type) {
                    (TouchPhase::Start, PointerType::Touch) => {
                        drag_start.replace(Some((finger.id, finger.page.y)));
                    }
                    (TouchPhase::Move, PointerType::Touch) => {
                        if let Some((id, y)) = drag_start.get()
                            && id == finger.id
                            && (finger.page.y - y).0.abs() >= 8.
                        {
                            drag_start.replace(None);
                            if editing.get_untracked() {
                                search.blur();
                                focus_panel();
                            }
                        }
                    }
                    _ => {
                        drag_start.replace(None);
                    }
                }
            })
            .on_scroll(move |e: &nsh_core::element::ScrollEvent| {
                if count.get_untracked() < rows.with_untracked(Vec::len)
                    && e.content_size.height.0 - e.offset.y.0 - e.size.height.0 <= 200.
                    && last_height.get() != Some(e.content_size.height)
                {
                    last_height.replace(Some(e.content_size.height));
                    more();
                }
            })
            .child(when(
                move || create.get().is_some(),
                move || {
                    crate::button(move || {
                        format!(
                            "{} {}",
                            local("Add", "添加"),
                            create.get().unwrap_or_default()
                        )
                    })
                    .on_click(move || {
                        if let Some(label) = create.get_untracked() {
                            edit(
                                SearchableItem {
                                    id: label.clone(),
                                    label,
                                    ..Default::default()
                                },
                                TokenizerChangeType::Create,
                            );
                            set_query("".into());
                            search.focus();
                        }
                    })
                },
            ))
            .child(when(
                move || pending.get(),
                move || {
                    crate::spinner()
                        .role(Some(AccessibilityRole::Image))
                        .size(crate::SpinnerSize::Md)
                },
            ))
            .child(when(is_empty, move || {
                dynamic(move || match props.empty_search_text.get() {
                    Some(node) if !matches!(node, NodeContent::Text(_)) => view()
                        .element_ref(&empty_content)
                        .child(node.render(host, "emptySearchText"))
                        .into_element(),
                    empty => crate::empty_state(empty.map_or_else(
                        || local("No results found", "未找到结果").to_owned(),
                        |n| n.plain_text(),
                    ))
                    .description(Some(empty_description().into()))
                    .is_compact(true)
                    .into_element(),
                })
            }))
            .child(when(
                move || !rows.with(Vec::is_empty),
                move || {
                    view()
                        .web_element(WebElement::Ul)
                        .role(AccessibilityRole::List)
                        .child(choices())
                },
            ))
    };
    let footer = move || {
        view()
            .flex_row()
            .gap(px(8.))
            .child(footer_action(
                || local("Clear all", "全部清除"),
                crate::ButtonVariant::Secondary,
                clear,
                move || {
                    draft
                        .with(|d| d.items.is_empty())
                        .then(|| local("Nothing selected", "未选择任何项").into())
                },
                move || confirm(Confirmation::Clear),
            ))
            .child(footer_action(
                || local("Save", "保存"),
                crate::ButtonVariant::Primary,
                save_focus,
                move || {
                    let limit = max.get()?;
                    draft.with(|d| d.items.len() > limit as usize).then(|| {
                        format!(
                            "{}{}{}",
                            local("Select up to ", "最多可选择 "),
                            limit,
                            if limit == 1 {
                                local(" item", " 项")
                            } else {
                                local(" items", " 项")
                            }
                        )
                        .into()
                    })
                },
                save,
            ))
    };
    let panel_content = move || {
        let content = view()
            .element_ref(&panel)
            .focusable(!web)
            .p(px(12.))
            .gap(px(8.))
            .min_h(px(0.))
            .child(text(field.label).role(AccessibilityRole::Header))
            .child(
                input()
                    .element_ref(&search)
                    .on_focus(move || editing.set(true))
                    .on_blur(move || editing.set(false))
                    .label(move || format!("{} {}", local("Search", "搜索"), field.label.get()))
                    .placeholder(move || local("Search…", "搜索…"))
                    .value(move || query.get().to_string())
                    .h(px(36.))
                    .border_1()
                    .border_color(theme::border)
                    .on_change(move |v: &str| set_query(v.to_owned().into())),
            )
            .child(options())
            .child(footer())
            .child(announcements.region());
        if web {
            use crate::components::dialog::focus_guard;
            view()
                .child(focus_guard(move || save_focus.button.focus()))
                .child(content)
                .child(focus_guard(move || search.focus()))
                .into_element()
        } else {
            content.into_element()
        }
    };
    view()
        .min_w(px(0.))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .border_1()
                .rounded(px(6.))
                .border_color(move || field.status_color())
                .child(super::super::chat::slot(
                    props.start_icon,
                    host,
                    "startIcon",
                ))
                .child(
                    FocusableButton::from_ref(trigger).wrap_trigger(
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .accessibility_state(move || AccessibilityState {
                                expanded: Some(open.get()),
                                has_popup: true,
                                invalid: field.invalid(),
                                ..Default::default()
                            })
                            .label(move || field.name())
                            .optional_accessibility_description(move || {
                                let mut parts = Vec::new();
                                if let Some(help) =
                                    field.description(props.disabled_message.get(), false)
                                {
                                    parts.push(help.to_string());
                                }
                                let items = props.value.get();
                                if !items.is_empty() {
                                    parts.push(format!(
                                        "{} {}. {}",
                                        items.len(),
                                        local("selected", "项已选"),
                                        items
                                            .iter()
                                            .map(|v| v.label.as_ref())
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    ));
                                }
                                (!parts.is_empty()).then(|| parts.join(". ").into())
                            })
                            .flex_1()
                            .min_h(move || props.size.get().height())
                            .p(px(4.))
                            .justify_center()
                            .on_press(begin)
                            .child(text(move || {
                                let items = props.value.get();
                                if items.is_empty() {
                                    props.placeholder.get().unwrap_or_default().to_string()
                                } else if props.render_token.get().is_some() {
                                    String::new()
                                } else {
                                    items
                                        .iter()
                                        .map(|i| i.label.as_ref())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                }
                            })),
                        move || props.is_disabled.get(),
                    ),
                )
                .child(when(
                    move || props.render_token.get().is_some(),
                    move || {
                        view().flex_row().flex_wrap().child(dynamic(move || {
                            props.value.get().into_iter().map(token).collect::<Vec<_>>()
                        }))
                    },
                ))
                .child(super::super::chat::slot(
                    props.end_content,
                    host,
                    "endContent",
                )),
        )
        .child(
            nsh_base::sheet()
                .side(Placement::Bottom)
                .open(move || Some(open.get()))
                .accessibility_label(move || Some(field.label.get()))
                .close_on_escape(true)
                .close_on_swipe(true)
                .close_on_backdrop_press(true)
                .popup_style(|s| {
                    s.bg(theme::surface())
                        .rounded_t(px(16.))
                        .max_h(relative(0.85))
                })
                // The modal still owns keyboard focus during its exit animation.
                .on_close(move || {
                    if !open.get_untracked() {
                        restore_focus();
                    }
                })
                .on_open_change(move |e: &nsh_base::SheetEvent| {
                    if matches!(e, nsh_base::SheetEvent::OpenChange(false, _))
                        && open.get_untracked()
                    {
                        dismiss();
                    }
                })
                .child(when(
                    move || open.get(),
                    move || super::super::table::layer_content(panel_content()),
                )),
        )
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenizerChangeType::*;

    fn item(id: &str) -> SearchableItem {
        SearchableItem {
            id: id.to_owned().into(),
            label: id.to_owned().into(),
            ..Default::default()
        }
    }

    #[test]
    fn save_uses_the_last_edit_that_survives_or_a_net_change() {
        let mut draft = Draft::new(vec![item("A"), item("B")]);
        draft.edit(item("A"), Remove);
        draft.edit(item("A"), Add);
        assert_eq!(draft.change(), None);
        draft.edit(item("C"), Create);
        assert_eq!(draft.change(), Some((Create, item("C"))));
        draft.edit(item("B"), Remove);
        draft.edit(item("D"), Add);
        draft.edit(item("D"), Remove);
        assert_eq!(draft.change(), Some((Remove, item("B"))));
        draft.edit(item("B"), Add);
        assert_eq!(draft.change(), Some((Add, item("C"))));
    }

    #[test]
    fn query_rows_keep_the_opening_order_and_include_missing_selected_items() {
        let mut draft = Draft::new(vec![item("Red"), item("Blue")]);
        draft.edit(item("Red"), Remove);
        draft.edit(item("Green"), Create);
        assert_eq!(
            draft.rows(vec![item("Beige"), item("Red")], "E"),
            vec![item("Red"), item("Blue"), item("Green"), item("Beige")]
        );
        assert_eq!(draft.rows(vec![item("Blue")], " blu "), vec![item("Blue")]);
    }
}
