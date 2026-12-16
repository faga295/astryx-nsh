mod trigger;
use super::{
    field::{
        FieldLabelIds, accent_muted, control_foreground, control_surface, effective_rtl,
        field_props, hover_inset_ring_color, inline_row, input_clear_button,
        input_group_item_class, local, secondary_icon_slot, tip,
    },
    indicator::{
        IndicatorPosition, IndicatorSize, MultiSelectionIndicatorState,
        checkbox_indicator_interactive,
    },
    interaction::{self, DisabledTabStop, FocusRingTone},
    search_groups::{
        has_inline_status_icon, inline_status_indicator, panel_search_input, trigger_chevron,
    },
    selector::{self, Row},
};
use crate::{
    CallbackProp, ContentRenderer, FieldSize, NodeContent, PopoverChildren, PopoverPresentation,
    PopoverRole, SelectorItem, SelectorOptionData, SelectorVariant, SyncCallbackProp, theme,
};
use nsh_core::{AccessibilityState, PointerEvents, element::Settles, keymap::When, prelude::*};
pub use trigger::*;

#[derive(Clone, Debug, PartialEq, Props)]
struct MultiSelectorCheckboxProps {
    state: Prop<MultiSelectionIndicatorState>,
    disabled: Prop<bool>,
    hovered: Prop<bool>,
}

/// Gives each option row its own host `NodeId` so `<IndicatorProvider>` slot keys never collide.
#[component]
fn MultiSelectorCheckbox(
    props: MultiSelectorCheckboxProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let ind_focus = signal(false);
    checkbox_indicator_interactive(
        cx.__host(),
        move || props.state.get(),
        || IndicatorSize::Sm,
        move || props.disabled.get(),
        || false,
        move || props.hovered.get(),
        || false,
        ind_focus,
        false,
    )
}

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
    #[prop(default)] pub variant:Prop<SelectorVariant>,
    pub control_class_name:Prop<Option<SharedString>>,
    #[prop(default)] pub control_style:Prop<nsh_core::element::Style>,
    #[prop(default)] pub indicator_position:Prop<IndicatorPosition>,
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
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let input_group = use_context::<super::input_group::InputGroupState>();
    let in_group = input_group.is_some();
    let effective_size =
        computed(move || input_group.map_or_else(|| props.size.get(), |g| g.size.get()));
    let effective_disabled = computed(move || {
        props.is_disabled.get() || input_group.is_some_and(|g| g.disabled.get())
    });
    let mut field = props.field();
    field.disabled = Prop::bind(move || effective_disabled.get());
    let owner = Owner::current();
    let frozen = computed(move || effective_disabled.get() || props.is_read_only.get());
    let open = signal(props.is_default_open.get_untracked() && !frozen.get_untracked());
    let sheet = super::popover::latched_sheet_open(
        move || open.get(),
        move || props.presentation.get(),
    );
    let overlay_presence = theme::LayerPresence::new(
        move || open.get() && !sheet.get(),
        theme::DURATION_EXIT,
        false,
    );
    let query = signal(String::new());
    let focused = signal(false);
    let search_focused = signal(false);
    let clear_focused = signal(false);
    let list_focused = signal(false);
    let composing = signal(false);
    let active = signal(None::<usize>);
    let lifecycle = super::action_lifecycle::OptimisticAction::<Vec<SharedString>>::new();
    let selected = computed(move || lifecycle.value(|| props.value.get()));
    let busy = computed(move || props.is_loading.get() || lifecycle.is_pending());
    let trigger = element_ref();
    let trigger_box = element_ref();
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
            out.insert(0, Choice::Create(trimmed.to_owned().into()));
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
        if next {
            let has_search = props.has_search.get_untracked();
            let custom_trigger = props.render_trigger.get_untracked().is_some();
            owner.run(|| {
                after_answer(move || {
                    if !open.get_untracked() {
                        return;
                    }
                    if has_search {
                        search.focus();
                    } else if !custom_trigger {
                        if sheet.get_untracked() {
                            list.focus();
                        } else {
                            trigger.focus();
                        }
                    }
                });
            });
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
    let move_active_edge = move |last: bool| {
        let indexes = choices.with_untracked(|r| {
            r.iter()
                .enumerate()
                .filter(|(_, r)| r.enabled())
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        });
        let Some(&i) = (if last { indexes.last() } else { indexes.first() }) else {
            return;
        };
        active.set(Some(i));
        if let Some(node) = refs.with_untracked(|r| r.get(i).copied()) {
            super::collection_focus::reveal(node);
        }
    };
    let key_accept_guard = stored(false);
    let press_accept_guard = stored(false);
    effect(move || {
        let has_focus =
            focused.get() || search_focused.get() || clear_focused.get() || list_focused.get();
        if frozen.get() || composing.get() || !has_focus {
            return;
        }
        if focused.get()
            && !open.get()
            && !props.has_search.get()
            && props.has_clear.get()
            && !selected.with(Vec::is_empty)
        {
            for key in ["delete", "backspace"] {
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        ..Default::default()
                    },
                    move |_| commit(vec![], None),
                );
            }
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
        if open.get() {
            for (key, last) in [
                ("home", false),
                ("end", true),
                ("pageup", false),
                ("pagedown", true),
            ] {
                if search_focused.get() && matches!(key, "home" | "end") {
                    continue;
                }
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        repeat: true,
                        ..Default::default()
                    },
                    move |_| move_active_edge(last),
                );
            }
            if !props.has_search.get() {
                for key in ["return", "space"] {
                    on_key_with(
                        key,
                        KeyOptions {
                            when: When::Always,
                            ..Default::default()
                        },
                        move |_| {
                            if press_accept_guard.replace(false) {
                                return;
                            }
                            key_accept_guard.replace(true);
                            accept();
                            owner.run(|| {
                                after_answer(move || {
                                    key_accept_guard.replace(false);
                                });
                            });
                        },
                    );
                }
            }
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    ..Default::default()
                },
                move |_| {
                    set_open(false);
                    if props.render_trigger.get_untracked().is_none() {
                        trigger.focus();
                    }
                },
            );
            for key in ["tab", "shift+tab"] {
                if !query.get().is_empty()
                    && ((search_focused.get() && key == "tab")
                        || (clear_focused.get() && key == "shift+tab"))
                {
                    continue;
                }
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        pass_through: true,
                        ..Default::default()
                    },
                    move |_| set_open(false),
                );
            }
        }
    });
    let active_descendant = move || {
        if open.get() {
            active
                .get()
                .and_then(|i| refs.with(|r| r.get(i).copied()))
        } else {
            None
        }
    };
    let panel = NodeContent::new(move || {
        view()
            .gap(px(4.))
            .child(when(
                move || props.has_search.get(),
                move || {
                    panel_search_input(
                        search,
                        list,
                        active_descendant,
                        query,
                        move || {
                            props
                                .search_placeholder
                                .get()
                                .unwrap_or_else(|| local("Search", "搜索").into())
                                .to_string()
                        },
                        move || local("Search", "搜索"),
                        true,
                        move |s: &str| query.set(s.to_owned()),
                        Some(Box::new(move |_: &str| {
                            if !composing.get() {
                                accept();
                            }
                        })),
                        move |f| search_focused.set(f),
                        move |c| composing.set(c),
                        move |f| clear_focused.set(f),
                    )
                },
            ))
            .child(
                scroll()
                    .element_ref(&list)
                    .focusable(move || sheet.get())
                    .on_focus(move || list_focused.set(true))
                    .on_blur(move || list_focused.set(false))
                    .native_id(&list_id.get())
                    .role(AccessibilityRole::Listbox)
                    .label(props.label)
                    .hint(move || local("Multi-select", "可多选"))
                    .max_h(move || px(window().height.0 * 0.55))
                    .child(dynamic(move || {
                        let rows = choices.get();
                        if rows.is_empty() {
                            return view()
                                .p(px(12.))
                                .items_center()
                                .justify_center()
                                .text_size(px(12.))
                                .text_color(theme::secondary_foreground)
                                .child(
                                    (if query.get().is_empty() {
                                        props.empty_text.get()
                                    } else {
                                        props.empty_search_text.get()
                                    })
                                    .unwrap_or_else(|| local("No options", "没有选项").into())
                                    .render(cx.__host(), "empty"),
                                )
                                .into_element();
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
                                                .px(px(8.))
                                                .py(px(4.))
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::secondary_foreground)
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
                                    let is_create = matches!(&row, Choice::Create(_));
                                    let data = row.clone();
                                    let indicator_state = computed(move || match &data {
                                        Choice::Option(o) => {
                                            if selected.with(|v| v.contains(&o.value)) {
                                                MultiSelectionIndicatorState::Checked
                                            } else {
                                                MultiSelectionIndicatorState::Unchecked
                                            }
                                        }
                                        Choice::All => choices.with(|r| {
                                            let mut total = 0usize;
                                            let mut picked = 0usize;
                                            for c in r {
                                                if let Choice::Option(o) = c
                                                    && o.disabled != Some(true)
                                                {
                                                    total += 1;
                                                    if selected.with(|v| v.contains(&o.value)) {
                                                        picked += 1;
                                                    }
                                                }
                                            }
                                            if total > 0 && picked == total {
                                                MultiSelectionIndicatorState::Checked
                                            } else if picked > 0 {
                                                MultiSelectionIndicatorState::Indeterminate
                                            } else {
                                                MultiSelectionIndicatorState::Unchecked
                                            }
                                        }),
                                        _ => MultiSelectionIndicatorState::Unchecked,
                                    });
                                    let checked = move || {
                                        indicator_state.get()
                                            == MultiSelectionIndicatorState::Checked
                                    };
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
                                    let make_indicator = move || {
                                        if is_create {
                                            crate::icon("plus")
                                                .size(crate::IconSize::Sm)
                                                .color(crate::IconColor::Secondary)
                                                .into_element()
                                        } else {
                                            multi_selector_checkbox()
                                                .state(move || indicator_state.get())
                                                .disabled(move || !enabled)
                                                .hovered(move || active.get() == Some(i))
                                                .into_element()
                                        }
                                    };
                                    let row_for_press = row.clone();
                                    interaction::non_focusable_option_press(
                                        view()
                                            .element_ref(&node)
                                            .role(AccessibilityRole::Option)
                                            .label(name)
                                            .accessibility_state(move || AccessibilityState {
                                                selected: checked(),
                                                checked: (!is_create).then(|| match indicator_state.get() {
                                                    MultiSelectionIndicatorState::Checked => {
                                                        nsh_core::Checked::True
                                                    }
                                                    MultiSelectionIndicatorState::Indeterminate => {
                                                        nsh_core::Checked::Mixed
                                                    }
                                                    MultiSelectionIndicatorState::Unchecked => {
                                                        nsh_core::Checked::False
                                                    }
                                                }),
                                                disabled: !enabled,
                                                ..Default::default()
                                            })
                                            .style_with(move |s| inline_row(s, effective_rtl()))
                                            .items_center()
                                            .gap(px(8.))
                                            .px(px(8.))
                                            .py(px(6.))
                                            .rounded(theme::radius_element)
                                            .text_color(theme::portal_foreground)
                                            .opacity(if enabled { 1.0_f32 } else { 0.5_f32 })
                                            .style_when(checked, |s| {
                                                s.font_weight(FontWeight::MEDIUM)
                                            })
                                            .style_when(
                                                move || active.get() == Some(i),
                                                |s| s.bg(theme::neutral),
                                            )
                                            .on_mouse_enter(move |_: &MouseEvent| {
                                                if enabled {
                                                    active.set(Some(i));
                                                }
                                            })
                                            .child(when(
                                                move || {
                                                    is_create
                                                        || props.indicator_position.get()
                                                            == IndicatorPosition::Start
                                                },
                                                make_indicator,
                                            ))
                                            .child(view().flex_1().min_w(px(0.)).child(body))
                                            .child(when(
                                                move || {
                                                    !is_create
                                                        && props.indicator_position.get()
                                                            == IndicatorPosition::End
                                                },
                                                make_indicator,
                                            )),
                                        move || !enabled,
                                        move |_| activate(row_for_press.clone()),
                                    )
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
    let parts = field.with_detached_when(move || props.variant.get() != SelectorVariant::Input);
    let show_status_icon = move || has_inline_status_icon(parts, in_group);
    let pointer_enabled = move || !effective_disabled.get() && !props.is_read_only.get();
    let is_input_variant = move || props.variant.get() == SelectorVariant::Input;
    let is_ghost_variant = move || props.variant.get() == SelectorVariant::Ghost;
    let trigger_fill = move || match props.variant.get() {
        SelectorVariant::Ghost => interaction::transparent_fill(),
        SelectorVariant::Secondary => theme::neutral(),
        SelectorVariant::Input => control_surface(),
    };
    let trigger_width = signal(px(0.));
    let room = signal(px(360.));
    let control = move || {
        provide_context(Some(disclosure));
        if props.render_trigger.with(Option::is_some) {
            return crate::popover()
                .is_open(move || Some(open.get()))
                .is_enabled(move || !frozen.get())
                .is_modal(false)
                .has_close_button(false)
                .presentation(props.presentation)
                .role(PopoverRole::None)
                .content(Some(panel.clone()))
                .on_open_change(move |v: &bool| set_open(*v))
                .children(Some(PopoverChildren::render(move |wiring| {
                    let renderer = props.render_trigger.get().expect("custom trigger");
                    let sheet = sheet.get();
                    let host_ref = element_ref();
                    host_ref.on_focus_in(move || focused.set(true));
                    host_ref.on_focus_out(move || focused.set(false));
                    view()
                        .element_ref(&host_ref)
                        .child(renderer.render(
                            cx.__host(),
                            "multi-selector:trigger".into(),
                            MultiSelectorRenderTriggerProps {
                                wiring: crate::PopoverTriggerRenderProps {
                                    aria_controls: list_id.get(),
                                    ..wiring.clone()
                                },
                                disabled: effective_disabled.get(),
                                read_only: props.is_read_only.get(),
                                busy: busy.get(),
                                popup: if sheet { "dialog" } else { "listbox" }.into(),
                                on_focus: on_focus.get(),
                                key_handler: key_handler.get(),
                            },
                        ))
                        .into_element()
                })))
                .into_element();
        }
        let disabled_fn = move || effective_disabled.get();
        let handle_press = move |e: &PressEvent| {
            if props.is_read_only.get_untracked() {
                return;
            }
            if open.get_untracked() {
                if e.clicks == 0 {
                    if !key_accept_guard.replace(false) && !props.has_search.get_untracked() {
                        press_accept_guard.replace(true);
                        accept();
                        owner.run(|| {
                            after_answer(move || {
                                press_accept_guard.replace(false);
                            });
                        });
                    }
                } else {
                    set_open(false);
                }
            } else {
                set_open(true);
            }
        };
        let inner_trigger = interaction::guarded_press(
            interaction::interactive_cursor(
                interaction::apply_disabled_contract(
                    view()
                        .element_ref(&trigger)
                        .flex_1()
                        .min_w(px(0.))
                        .style_with(move |s| inline_row(s, effective_rtl()))
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .min_h(move || {
                            let inset = if is_input_variant() { 2. } else { 0. };
                            px((effective_size.get().height().0 - inset).max(16.))
                        })
                        .role(AccessibilityRole::Combobox)
                        .label(move || parts.name())
                        .accessibility_controls(move || open.get().then_some(list))
                        .accessibility_active_descendant(active_descendant)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open.get()),
                            has_popup: !props.is_read_only.get(),
                            busy: busy.get(),
                            invalid: parts.invalid(),
                            ..Default::default()
                        })
                        .optional_accessibility_description(move || {
                            parts.description(
                                props.disabled_message.get(),
                                props.is_read_only.get(),
                            )
                        })
                        .focus_visible(move |s| {
                            if is_input_variant() {
                                s
                            } else {
                                interaction::focus_ring_style(s, FocusRingTone::Accent)
                            }
                        })
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .text_color(control_foreground)
                        .style_when(
                            move || !is_input_variant(),
                            |s| s.font_weight(FontWeight::MEDIUM),
                        )
                        .child(when(
                            move || props.start_icon.get().is_some(),
                            move || {
                                secondary_icon_slot()
                                    .content(props.start_icon)
                                    .host(cx.__host())
                                    .key_name("startIcon")
                            },
                        ))
                        .child(view().flex_1().min_w(px(0.)).child(dynamic(move || {
                            let values = selected.get();
                            let labels = all.with(|rows| {
                                values
                                    .iter()
                                    .map(|v| {
                                        selector::options(rows)
                                            .find(|o| &o.value == v)
                                            .map_or_else(
                                                || v.clone(),
                                                SelectorOptionData::title,
                                            )
                                    })
                                    .collect::<Vec<_>>()
                            });
                            if labels.is_empty() {
                                return text(props.placeholder.get().unwrap_or_else(|| {
                                    local("Select options", "选择选项").into()
                                }))
                                .truncate()
                                .text_color(theme::secondary_foreground)
                                .into_element();
                            }
                            match props.trigger_display.get() {
                                MultiSelectorTriggerDisplay::Count => text(
                                    if super::i18n::current_locale()
                                        .split(['-', '_'])
                                        .next()
                                        .is_some_and(|l| l.eq_ignore_ascii_case("zh"))
                                    {
                                        format!("已选择 {} 项", labels.len())
                                    } else {
                                        format!("{} selected", labels.len())
                                    },
                                )
                                .truncate()
                                .into_element(),
                                MultiSelectorTriggerDisplay::Labels => text(
                                    labels
                                        .iter()
                                        .map(|s| s.as_ref())
                                        .collect::<Vec<&str>>()
                                        .join(", "),
                                )
                                .truncate()
                                .into_element(),
                                MultiSelectorTriggerDisplay::Badges => {
                                    let limit = props.max_badges.get() as usize;
                                    let extra = labels.len().saturating_sub(limit);
                                    view()
                                        .style_with(move |s| inline_row(s, effective_rtl()))
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(4.))
                                        .children(labels.into_iter().take(limit).map(|label| {
                                            crate::badge().label(NodeContent::from(label))
                                        }))
                                        .child((extra > 0).then(|| {
                                            text(format!("+{extra}"))
                                                .text_color(theme::secondary_foreground)
                                                .font_weight(FontWeight::MEDIUM)
                                        }))
                                        .into_element()
                                }
                            }
                        }))),
                    disabled_fn,
                    DisabledTabStop::Focusable,
                ),
                pointer_enabled,
            ),
            disabled_fn,
            handle_press,
        );
        let mut trigger_row = interaction::non_button_pointer_activate(
            interaction::interactive_cursor(
                view()
                    .element_ref(&trigger_box)
                    .on_layout(move |b: &Bounds<Points>| trigger_width.set(b.size.width))
                    .app_class(move || {
                        let extra = in_group.then(input_group_item_class);
                        match (props.control_class_name.get(), extra) {
                            (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                            (Some(c), None) => Some(c),
                            (None, Some(e)) => Some(e),
                            (None, None) => None,
                        }
                    })
                    .inline_style(props.control_style)
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(12.))
                    .min_h(move || effective_size.get().height())
                    .z_index(1)
                    .border(move || px(if is_input_variant() { 1. } else { 0. }))
                    .border_color(move || parts.status_color())
                    .bg(trigger_fill)
                    .text_color(control_foreground)
                    .project_data("disabled", effective_disabled)
                    .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
                    .hover(move |s| {
                        if is_input_variant() {
                            s.inset_ring(move || {
                                if focused.get() || pointer_enabled() {
                                    px(2.)
                                } else {
                                    px(0.)
                                }
                            })
                            .inset_ring_color(move || {
                                if focused.get() {
                                    accent_muted()
                                } else {
                                    hover_inset_ring_color(parts.status.get())
                                }
                            })
                        } else {
                            s.bg(move || {
                                if pointer_enabled() {
                                    theme::button_hover(trigger_fill())
                                } else {
                                    trigger_fill()
                                }
                            })
                        }
                    })
                    .active(move |s| {
                        if is_input_variant() {
                            s
                        } else {
                            s.bg(move || {
                                if pointer_enabled() {
                                    theme::button_pressed(trigger_fill())
                                } else {
                                    trigger_fill()
                                }
                            })
                            .scale(move || {
                                if pointer_enabled() && !open.get() && !reduce_motion() {
                                    interaction::PRESS_SCALE_FACTOR
                                } else {
                                    1.0
                                }
                            })
                        }
                    })
                    .focus_within(move |s| {
                        if is_input_variant() {
                            s.z_index(2)
                                .border_color(move || {
                                    if parts.status.get().is_some() {
                                        parts.status_color()
                                    } else {
                                        theme::accent()
                                    }
                                })
                                .inset_ring(px(2.))
                                .inset_ring_color(accent_muted)
                        } else {
                            s
                        }
                    })
                    .opacity(move || {
                        if effective_disabled.get() {
                            0.5_f32
                        } else {
                            1.
                        }
                    })
                    .tooltip(tip(move || {
                        if effective_disabled.get() {
                            props.disabled_message.get().unwrap_or_default()
                        } else {
                            SharedString::default()
                        }
                    }))
                    .child(inner_trigger)
                    .child(when(
                        move || {
                            props.has_clear.get()
                                && !frozen.get()
                                && !selected.with(Vec::is_empty)
                        },
                        move || {
                            input_clear_button(
                                move || local("Clear selection", "清除选择").to_owned(),
                                move || {
                                    commit(vec![], None);
                                    trigger.focus();
                                },
                            )
                        },
                    ))
                    .child(when(
                        move || busy.get(),
                        || {
                            super::button::spinner_sized(
                                px(14.),
                                theme::secondary_foreground,
                            )
                        },
                    ))
                    .child(inline_status_indicator(parts, in_group))
                    .child(when(
                        move || !props.is_read_only.get() && !show_status_icon(),
                        move || trigger_chevron(move || open.get()),
                    )),
                pointer_enabled,
            ),
            move || !pointer_enabled(),
            handle_press,
        );
        if in_group {
            trigger_row = trigger_row
                .min_w(px(0.))
                .w(move || parts.width.get().map_or(Length::Auto, Length::from))
                .style_when(move || parts.width.get().is_none(), |s| s.flex_1())
                .style_when(
                    move || parts.width.get().is_some(),
                    |s| s.flex_shrink(1.0_f32),
                );
        } else {
            trigger_row = trigger_row
                .rounded(theme::radius_element)
                .style_when(move || !is_ghost_variant(), |s| s.w_full())
                .style_when(is_ghost_variant, |s| s.self_start());
        }
        let panel_for_overlay = panel.clone();
        let panel_for_sheet = panel.clone();
        trigger_row
            .child(when(
                move || overlay_presence.rendered.get(),
                move || {
                    let closing = move || {
                        overlay_presence.rendered.get() && !(open.get() && !sheet.get())
                    };
                    let panel_render = panel_for_overlay.clone();
                    overlay()
                        .closing(closing)
                        .anchor(&trigger_box)
                        .align(Align::Start)
                        .placement(Placement::Bottom)
                        .min_w(move || trigger_width.get())
                        .max_w(relative(1.))
                        .max_h(move || room.get())
                        .margin(px(8.))
                        .offset(px(4.))
                        .pointer_events(move || {
                            if closing() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .accessibility_elements_hidden(closing)
                        .on_position(move |p: &OverlayPosition| {
                            room.set(p.available.height.min(px(360.)))
                        })
                        .rounded(theme::radius_container)
                        .p(px(4.))
                        .border(px(1.))
                        .border_color(theme::portal_border)
                        .bg(theme::surface)
                        .text_color(theme::portal_foreground)
                        .shadow_lg()
                        .style_with(move |s| {
                            theme::layer_enter_style(
                                s,
                                overlay_presence.entered.get(),
                                theme::LayerMotionPlacement::Below,
                                effective_rtl(),
                            )
                        })
                        .on_press_outside(move |_: &Point<Points>| set_open(false))
                        .on_cancel(move || {
                            set_open(false);
                            trigger.focus();
                        })
                        .child(super::table::layer_content(move || {
                            panel_render.render(cx.__host(), "panel")
                        }))
                },
            ))
            .child(when(
                move || sheet.get(),
                move || {
                    let panel_render = panel_for_sheet.clone();
                    nsh_base::sheet()
                        .side(Placement::Bottom)
                        .open(move || Some(open.get()))
                        .accessibility_label(move || Some(parts.label.get()))
                        .close_on_escape(true)
                        .close_on_swipe(true)
                        .close_on_backdrop_press(true)
                        .popup_style(|s| {
                            s.bg(theme::surface())
                                .text_color(theme::portal_foreground())
                                .rounded_t(px(16.))
                                .max_h(relative(0.85))
                        })
                        .on_open_change(move |e: &nsh_base::SheetEvent| {
                            if matches!(e, nsh_base::SheetEvent::OpenChange(false, _)) {
                                set_open(false);
                                trigger.focus();
                            }
                        })
                        .child(when(
                            move || open.get(),
                            move || {
                                let panel_render = panel_render.clone();
                                super::table::layer_content(move || {
                                    panel_render.render(cx.__host(), "sheet-panel")
                                })
                            },
                        ))
                },
            ))
            .into_element()
    };
    let custom = computed(move || props.render_trigger.with(Option::is_some));
    super::media_theme::restore_media_theme_scope(outer_media, move || {
        if in_group {
            return control();
        }
        dynamic(move || {
            if custom.get() {
                return control();
            }
            parts
                .wrap_sized(
                    control(),
                    move || trigger.focus(),
                    None,
                    FieldLabelIds::default(),
                    cx.__host(),
                    effective_size,
                )
                .into_element()
        })
        .into_element()
    })
}
