mod trigger;
use super::{
    field::{FieldLabelIds, field_props, local},
    selector::{self, Row},
};
use crate::{
    CallbackProp, ContentRenderer, FieldSize, NodeContent, PopoverChildren, PopoverPresentation,
    PopoverRole, SelectorItem, SelectorOptionData, SyncCallbackProp, theme,
};
use nsh_core::{
    AccessibilityState,
    element::{Settles, input},
    keymap::When,
    prelude::*,
};
pub use trigger::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum MultiSelectorTriggerDisplay {
    #[default]
    Count,
    Labels,
    Badges,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum MultiSelectorChangeType {
    #[default]
    Create,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MultiSelectorChange {
    pub r#type: MultiSelectorChangeType,
    pub query: SharedString,
}

enum PanelCommand {
    Open,
    Close,
    Toggle,
}

/// Imperatively operate the selector's own panel.
#[class(interface)]
pub struct MultiSelectorHandle {
    command: super::callback::UiCommand<PanelCommand>,
    open: std::rc::Rc<std::cell::Cell<bool>>,
}

#[class]
impl MultiSelectorHandle {
    pub fn open(&self) {
        self.command.send(PanelCommand::Open);
    }
    pub fn close(&self) {
        self.command.send(PanelCommand::Close);
    }
    pub fn toggle(&self) {
        self.command.send(PanelCommand::Toggle);
    }
    pub fn is_open(&self) -> bool {
        self.open.get()
    }
}

field_props!(MultiSelectorProps {
    pub handle_ref: Prop<Option<super::control_ref::ControlRef<MultiSelectorHandle>>>,
    pub options: Prop<Vec<SelectorItem>>,
    pub value: Prop<Vec<SharedString>>,
    pub on_change: Prop<Option<SyncCallbackProp<(Vec<SharedString>,Option<MultiSelectorChange>)>>>,
    pub change_action: Prop<Option<CallbackProp<Vec<SharedString>,Settles>>>,
    pub placeholder:Prop<Option<SharedString>>,
    #[prop(default)] pub is_read_only:Prop<bool>,
    #[prop(default)] pub is_loading:Prop<bool>,
    pub disabled_message:Prop<Option<SharedString>>,
    #[prop(default)] pub size:Prop<FieldSize>,
    pub start_icon:Prop<Option<NodeContent>>,
    #[prop(default)] pub has_clear:Prop<bool>,
    #[prop(default)] pub has_select_all:Prop<bool>,
    pub select_all_label:Prop<Option<SharedString>>,
    #[prop(default)] pub has_search:Prop<bool>,
    pub search_placeholder:Prop<Option<SharedString>>,
    pub empty_text:Prop<Option<NodeContent>>,
    pub empty_search_text:Prop<Option<NodeContent>>,
    #[prop(default)] pub has_create:Prop<bool>,
    #[prop(default)] pub trigger_display:Prop<MultiSelectorTriggerDisplay>,
    #[prop(default=3u32)] pub max_badges:Prop<u32>,
    pub render_trigger:Prop<Option<ContentRenderer<MultiSelectorRenderTriggerProps>>>,
    pub render_option:Prop<Option<ContentRenderer<SelectorOptionData>>>,
    #[prop(default)] pub presentation:Prop<PopoverPresentation>,
    #[prop(default)] pub is_default_open:Prop<bool>,
});
#[derive(Clone, Debug, PartialEq, Event)]
pub enum MultiSelectorEvent {
    #[args(event)]
    OpenChange(bool),
}

#[derive(Clone, Debug, PartialEq)]
enum Choice {
    All,
    Option(SelectorOptionData),
    Heading(SharedString),
    Divider,
    Create(SharedString),
}
impl Choice {
    fn enabled(&self) -> bool {
        match self {
            Self::All | Self::Create(_) => true,
            Self::Option(o) => o.disabled != Some(true),
            _ => false,
        }
    }
}
/// Select multiple options without closing the list. Bulk changes apply to enabled matches.
#[component]
pub fn MultiSelector(props: MultiSelectorProps, cx: Scope<MultiSelectorEvent>) -> impl IntoElement {
    let field = props.field();
    let owner = Owner::current();
    let frozen = computed(move || props.is_disabled.get() || props.is_read_only.get());
    let open = signal(props.is_default_open.get_untracked() && !frozen.get_untracked());
    let query = signal(String::new());
    let focused = signal(false);
    let composing = signal(false);
    let active = signal(None::<usize>);
    let lifecycle = super::action_lifecycle::OptimisticAction::<Vec<SharedString>>::new();
    let selected = computed(move || lifecycle.value(|| props.value.get()));
    let busy = computed(move || props.is_loading.get() || lifecycle.is_pending());
    let trigger = element_ref();
    let list = element_ref();
    let list_id = stored(SharedString::from(format!(
        "astryx-multi-selector-{}-listbox",
        cx.__host()
    )));
    let disclosure = super::popover::PopoverDisclosure {
        target: list,
        available: computed(move || !props.is_read_only.get()),
        busy,
    };
    let search = element_ref();
    let refs = signal(Vec::<ElementRef>::new());
    let at_open = signal(selected.get_untracked());
    let all = computed(move || selector::rows(props.options.get(), ""));
    let choices = computed(move || {
        let search = query.get();
        let mut rows = selector::rows(props.options.get(), &search);
        for group in rows.split_mut(|r| !matches!(r, Row::Item(_))) {
            group.sort_by_key(
                |r| matches!(r,Row::Item(o) if !at_open.with(|v|v.contains(&o.value))),
            );
        }
        let mut out = vec![];
        if props.has_select_all.get() && selector::options(&rows).any(|o| o.disabled != Some(true))
        {
            out.push(Choice::All);
        }
        out.extend(rows.into_iter().map(|r| match r {
            Row::Item(o) => Choice::Option(o),
            Row::Heading(_, t) => Choice::Heading(t),
            Row::Divider(_) => Choice::Divider,
        }));
        let trimmed = search.trim();
        if props.has_create.get()
            && props.has_search.get()
            && !props.is_loading.get()
            && !trimmed.is_empty()
            && !all.with(|r| {
                selector::options(r).any(|o| o.title().to_lowercase() == trimmed.to_lowercase())
            })
        {
            out.push(Choice::Create(trimmed.to_owned().into()));
        }
        out
    });
    let set_open = move |next: bool| {
        if next && frozen.get_untracked() || next == open.get_untracked() {
            return;
        }
        query.set(String::new());
        if next {
            at_open.set(selected.get_untracked());
        }
        open.set(next);
        cx.emit(MultiSelectorEvent::OpenChange(next));
        if next && props.has_search.get() {
            after_answer(move || search.focus());
        }
    };
    super::control_ref::ControlRef::install(props.handle_ref, move || {
        let current = std::rc::Rc::new(std::cell::Cell::new(open.get_untracked()));
        let mounted = current.clone();
        effect(move || mounted.set(open.get()));
        let disposed = current.clone();
        cleanup(move || disposed.set(false));
        MultiSelectorHandle {
            open: current,
            command: super::callback::UiCommand::new(move |action| {
                let next = match action {
                    PanelCommand::Open => true,
                    PanelCommand::Close => false,
                    PanelCommand::Toggle => !open.get_untracked(),
                };
                set_open(next);
            }),
        }
    });
    effect(move || {
        if frozen.get() {
            set_open(false);
        }
    });
    effect(move || {
        let first = choices.with(|rows| rows.iter().position(Choice::enabled));
        active.set(first);
    });
    let commit = move |values: Vec<SharedString>, change: Option<MultiSelectorChange>| {
        if frozen.get_untracked() {
            return;
        }
        let handler = props
            .on_change
            .get_untracked()
            .map(|cb| cb.call((values.clone(), change)));
        let action = props.change_action.get_untracked();
        owner.run(|| {
            spawn(async move {
                let result = match handler {
                    Some(job) => job.await,
                    None => Ok(()),
                };
                if let Err(e) = result {
                    eprintln!("MultiSelector onChange: {e}");
                    return;
                }
                if let Some(job) = action
                    && let Err(e) = lifecycle.run_action(values.clone(), job.call(values)).await
                {
                    eprintln!("MultiSelector changeAction: {e}");
                }
            })
        });
    };
    let activate = move |choice: Choice| {
        if !choice.enabled() {
            return;
        }
        let mut next = selected.get_untracked();
        let mut change = None;
        match choice {
            Choice::All => {
                let enabled = choices.with_untracked(|r| {
                    r.iter()
                        .filter_map(|row| match row {
                            Choice::Option(o) if o.disabled != Some(true) => Some(o.value.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                });
                if enabled.iter().all(|v| next.contains(v)) {
                    next.retain(|v| !enabled.contains(v));
                } else {
                    for v in enabled {
                        if !next.contains(&v) {
                            next.push(v);
                        }
                    }
                }
            }
            Choice::Create(q) => {
                if !next.contains(&q) {
                    next.push(q.clone());
                }
                change = Some(MultiSelectorChange {
                    r#type: MultiSelectorChangeType::Create,
                    query: q,
                });
                query.set(String::new());
            }
            Choice::Option(o) => {
                if next.contains(&o.value) {
                    next.retain(|v| v != &o.value);
                } else {
                    next.push(o.value);
                }
            }
            _ => return,
        }
        commit(next, change);
    };
    let accept = move || {
        if let Some(i) = active.get_untracked()
            && let Some(row) = choices.with_untracked(|r| r.get(i).cloned())
        {
            activate(row);
        }
    };
    let move_active = move |down: bool| {
        if !open.get_untracked() {
            set_open(true);
            return;
        }
        let indexes = choices.with_untracked(|r| {
            r.iter()
                .enumerate()
                .filter(|(_, r)| r.enabled())
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        });
        if indexes.is_empty() {
            return;
        }
        let pos = indexes
            .iter()
            .position(|i| Some(*i) == active.get_untracked());
        let i = indexes[match (pos, down) {
            (Some(p), true) => (p + 1) % indexes.len(),
            (Some(p), false) => (p + indexes.len() - 1) % indexes.len(),
            (None, true) => 0,
            (None, false) => indexes.len() - 1,
        }];
        active.set(Some(i));
        if let Some(node) = refs.with_untracked(|r| r.get(i).copied()) {
            super::collection_focus::reveal(node);
        }
    };
    effect(move || {
        if frozen.get() || composing.get() || (!open.get() && !focused.get()) {
            return;
        }
        for (key, down) in [("down", true), ("up", false)] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    ..Default::default()
                },
                move |_| move_active(down),
            );
        }
        if open.get() && !props.has_search.get() {
            for key in ["return", "space"] {
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        ..Default::default()
                    },
                    move |_| accept(),
                );
            }
        }
    });
    let panel = NodeContent::new(move || {
        view()
            .gap(px(4.))
            .child(when(
                move || props.has_search.get(),
                move || {
                    input()
                        .role(AccessibilityRole::Textbox)
                        .element_ref(&search)
                        .auto_focus(true)
                        .label(move || local("Search", "搜索"))
                        .placeholder(move || {
                            props
                                .search_placeholder
                                .get()
                                .unwrap_or_else(|| local("Search", "搜索").into())
                                .to_string()
                        })
                        .value(move || query.get())
                        .on_change(move |s: &str| query.set(s.to_owned()))
                        .on_composition_change(move |e: &nsh_core::element::Composition| {
                            composing.set(e.composing)
                        })
                        .submit_behavior(nsh_core::SubmitBehavior::Submit)
                        .on_submit(move |_: &str| {
                            if !composing.get() {
                                accept();
                            }
                        })
                },
            ))
            .child(
                scroll()
                    .element_ref(&list)
                    .native_id(&list_id.get())
                    .role(AccessibilityRole::Listbox)
                    .label(props.label)
                    .max_h(move || px(window().height.0 * 0.55))
                    .child(dynamic(move || {
                        let rows = choices.get();
                        if rows.is_empty() {
                            return (if query.get().is_empty() {
                                props.empty_text.get()
                            } else {
                                props.empty_search_text.get()
                            })
                            .unwrap_or_else(|| local("No options", "没有选项").into())
                            .render(cx.__host(), "empty");
                        }
                        let nodes = rows.iter().map(|_| element_ref()).collect::<Vec<_>>();
                        refs.set(nodes.clone());
                        view()
                            .children(rows.into_iter().zip(nodes).enumerate().map(
                                |(i, (row, node))| {
                                    let name: SharedString = match &row {
                                        Choice::Heading(title) => {
                                            return text(title.clone())
                                                .role(AccessibilityRole::Header)
                                                .into_element();
                                        }
                                        Choice::Divider => return crate::divider().into_element(),
                                        Choice::Option(o) => o.title(),
                                        Choice::Create(q) => {
                                            format!("{} “{}”", local("Create", "创建"), q).into()
                                        }
                                        Choice::All => props
                                            .select_all_label
                                            .get()
                                            .unwrap_or_else(|| local("Select all", "全选").into()),
                                    };
                                    let data = row.clone();
                                    let checked = computed(move || match &data {
                                        Choice::Option(o) => {
                                            selected.with(|v| v.contains(&o.value))
                                        }
                                        Choice::All => choices.with(|r| {
                                            r.iter()
                                                .filter_map(|c| match c {
                                                    Choice::Option(o)
                                                        if o.disabled != Some(true) =>
                                                    {
                                                        Some(o)
                                                    }
                                                    _ => None,
                                                })
                                                .all(|o| selected.with(|v| v.contains(&o.value)))
                                        }),
                                        _ => false,
                                    });
                                    let enabled = row.enabled();
                                    let body = match (&row, props.render_option.get()) {
                                        (Choice::Option(o), Some(render)) => render.render_value(
                                            cx.__host(),
                                            format!("option:{}", o.value),
                                            o.clone(),
                                        ),
                                        (Choice::Option(o), None) => {
                                            let host = cx.__host();
                                            let scope: SharedString =
                                                format!("option:{}", o.value).into();
                                            crate::selector_option()
                                                .label(NodeContent::from(name.clone()))
                                                .description(
                                                    o.description.clone().map(|content| {
                                                        content.with_host_scope(host, scope.clone())
                                                    }),
                                                )
                                                .icon(o.icon.clone().map(|content| {
                                                    content.with_host_scope(host, scope.clone())
                                                }))
                                                .end_content(o.action.clone().map(|content| {
                                                    content.with_host_scope(host, scope.clone())
                                                }))
                                                .into_element()
                                        }
                                        _ => text(name.clone()).into_element(),
                                    };
                                    view()
                                        .element_ref(&node)
                                        .role(AccessibilityRole::Option)
                                        .disabled(!enabled)
                                        .label(name)
                                        .accessibility_state(move || AccessibilityState {
                                            selected: checked.get(),
                                            disabled: !enabled,
                                            ..Default::default()
                                        })
                                        .flex_row()
                                        .gap(px(6.))
                                        .p(px(6.))
                                        .style_when(
                                            move || active.get() == Some(i),
                                            |s| s.bg(theme::neutral),
                                        )
                                        .on_press(move || activate(row.clone()))
                                        .child(
                                            text(move || if checked.get() { "✓" } else { " " })
                                                .accessibility_elements_hidden(true),
                                        )
                                        .child(body)
                                        .into_element()
                                },
                            ))
                            .into_element()
                    })),
            )
    });
    let key_handler = stored(super::callback::UiCommand::new(move |key: SharedString| {
        if frozen.get_untracked() || composing.get_untracked() {
            return;
        }
        match key.as_ref() {
            "ArrowDown" => move_active(true),
            "ArrowUp" => move_active(false),
            "Enter" | " " if !open.get_untracked() => set_open(true),
            "Enter" if open.get_untracked() => accept(),
            "Escape" => set_open(false),
            _ => {}
        }
    }));
    let on_focus = stored(crate::UiAction::new(move || focused.set(true)));
    let control =
        move || {
            let sheet = super::popover::latched_sheet_open(
                move || open.get(),
                move || props.presentation.get(),
            );
            provide_context(Some(disclosure));
            crate::popover()
                .is_open(move || Some(open.get()))
                .is_enabled(move || !frozen.get())
                .is_modal(false)
                .has_close_button(false)
                .presentation(props.presentation)
                .role(PopoverRole::None)
                .content(Some(panel.clone()))
                .on_open_change(move |v: &bool| set_open(*v))
                .children(Some(PopoverChildren::render(move |wiring| {
                    if let Some(renderer) = props.render_trigger.get() {
                        let sheet = sheet.get();
                        let host_ref = element_ref();
                        host_ref.on_focus_in(move || focused.set(true));
                        host_ref.on_focus_out(move || focused.set(false));
                        return view()
                            .element_ref(&host_ref)
                            .child(renderer.render(
                                cx.__host(),
                                "multi-selector:trigger".into(),
                                MultiSelectorRenderTriggerProps {
                                    wiring: crate::PopoverTriggerRenderProps {
                                        aria_controls: list_id.get(),
                                        ..wiring.clone()
                                    },
                                    disabled: props.is_disabled.get(),
                                    read_only: props.is_read_only.get(),
                                    busy: busy.get(),
                                    popup: if sheet { "dialog" } else { "listbox" }.into(),
                                    on_focus: on_focus.get(),
                                    key_handler: key_handler.get(),
                                },
                            ))
                            .into_element();
                    }
                    wiring.trigger_ref.attach(trigger);
                    view()
                        .element_ref(&trigger)
                        .role(AccessibilityRole::Combobox)
                        .label(move || field.name())
                        .focusable(true)
                        .disabled(props.is_disabled)
                        .accessibility_controls(move || open.get().then_some(list))
                        .accessibility_active_descendant(move || {
                            if open.get() {
                                active.get().and_then(|i| refs.with(|r| r.get(i).copied()))
                            } else {
                                None
                            }
                        })
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open.get()),
                            has_popup: !props.is_read_only.get(),
                            busy: busy.get(),
                            invalid: field.invalid(),
                            ..Default::default()
                        })
                        .optional_accessibility_description(move || {
                            field.description(props.disabled_message.get(), false)
                        })
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .on_press(move || set_open(!open.get_untracked()))
                        .h(move || props.size.get().height())
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .px(px(8.))
                        .border_1()
                        .rounded(px(6.))
                        .border_color(move || field.status_color())
                        .text_color(theme::foreground)
                        .child(super::chat::slot(
                            props.start_icon,
                            cx.__host(),
                            "startIcon",
                        ))
                        .child(dynamic(move || {
                            let values = selected.get();
                            let labels = all.with(|rows| {
                                values
                                    .iter()
                                    .map(|v| {
                                        selector::options(rows)
                                            .find(|o| &o.value == v)
                                            .map_or_else(|| v.clone(), SelectorOptionData::title)
                                    })
                                    .collect::<Vec<_>>()
                            });
                            if labels.is_empty() {
                                return text(props.placeholder.get().unwrap_or_else(|| {
                                    local("Select options", "选择选项").into()
                                }))
                                .into_element();
                            }
                            match props.trigger_display.get() {
                                MultiSelectorTriggerDisplay::Count => {
                                    text(if nsh_core::element::locale().language() == "zh" {
                                        format!("已选择 {} 项", labels.len())
                                    } else {
                                        format!("{} selected", labels.len())
                                    })
                                    .into_element()
                                }
                                MultiSelectorTriggerDisplay::Labels => text(
                                    labels
                                        .iter()
                                        .map(|s| s.as_ref())
                                        .collect::<Vec<&str>>()
                                        .join(", "),
                                )
                                .into_element(),
                                MultiSelectorTriggerDisplay::Badges => {
                                    let limit = props.max_badges.get() as usize;
                                    let extra = labels.len().saturating_sub(limit);
                                    view()
                                        .flex_row()
                                        .gap(px(4.))
                                        .children(labels.into_iter().take(limit).map(|label| {
                                            crate::badge().label(NodeContent::from(label))
                                        }))
                                        .child((extra > 0).then(|| text(format!("+{extra}"))))
                                        .into_element()
                                }
                            }
                        }))
                        .into_element()
                })))
        };
    let custom = computed(move || props.render_trigger.with(Option::is_some));
    dynamic(move || {
        if custom.get() {
            return control().into_element();
        }
        let clear = when(
            move || props.has_clear.get() && !frozen.get() && !selected.with(Vec::is_empty),
            move || {
                crate::icon_button(
                    move || local("Clear selection", "清除选择"),
                    NodeContent::new(|| crate::icon("close").size(crate::IconSize::Sm)),
                )
                .on_click(move || {
                    commit(vec![], None);
                    trigger.focus();
                })
            },
        );
        field
            .wrap(
                view()
                    .flex_row()
                    .items_center()
                    .child(control())
                    .child(clear),
                move || trigger.focus(),
                None,
                FieldLabelIds::default(),
                cx.__host(),
            )
            .into_element()
    })
}
