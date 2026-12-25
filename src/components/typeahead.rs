use super::{
    field::{
        FieldLabelIds, accent_muted, body_input_font_size, control_foreground, control_surface,
        effective_rtl, field_props, hover_inset_ring_color, inline_row, input_clear_button, local,
        secondary_icon_slot, tip,
    },
    interaction,
    search_groups::GroupOrder,
    search_source::{QueryEntries, QueryEntrySource, SearchConsumer, SearchPhase, Suggestions},
    token::{TokenNamingContext, with_token_context},
};
use crate::{
    ButtonClickHandler, ButtonSize, ContentRenderer, FieldSize, NodeContent, SearchSource,
    SearchableItem, TextEntryEvent, TextEntryHandler, theme,
};
use nsh_core::{
    AccessibilityState, AutoFill, LineHeight, PointerEvents, ReturnKeyType, SubmitBehavior,
    element::{NodeRef, input},
    keymap::When,
    prelude::*,
};

use unicode_segmentation::UnicodeSegmentation;

macro_rules! search_props {
    ($( $(#[$attr:meta])* $key:ident: $ty:ty, )*) => {
        field_props!(TypeaheadProps {
            $( $(#[$attr])* pub $key: Prop<$ty>, )*
            pub value: Prop<Option<SearchableItem>>,
            pub disabled_message: Prop<Option<SharedString>>,
            #[prop(default=true)] pub has_clear: Prop<bool>,
            pub start_icon: Prop<Option<NodeContent>>,
        });

        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct BaseTypeaheadProps {
            $( $(#[$attr])* pub $key: Prop<$ty>, )*
            pub value: Prop<Option<SearchableItem>>,
            /// Accessible name of the input. The base field renders no visible label.
            #[prop(default)]
            pub label: Prop<SharedString>,
            #[prop(default)] pub is_disabled: Prop<bool>,
            /// Keep a disabled input in the keyboard sequence and prevent edits.
            #[prop(default)] pub is_focusable_disabled: Prop<bool>,
            /// Append local choices after settled source results, or without a fetch below the threshold.
            #[prop(default, rename = "__queryEntries")] pub query_entries: Prop<Option<QueryEntries>>,
            pub anchor_ref: Prop<Option<NodeRef>>,
            /// Measured inline size of a caller-owned anchor.
            #[prop(default)] pub anchor_width: Prop<Option<f32>>,
            #[prop(default)] pub input_x_style: Prop<nsh_core::element::InputPartStyle>,
        }

        impl BaseTypeaheadProps {
            fn control(&self) -> TypeaheadProps {
                TypeaheadProps {
                    $( $key: self.$key, )*
                    value: self.value,
                    label: self.label,
                    is_disabled: self.is_disabled,
                    has_clear: Prop::new(false),
                    ..Default::default()
                }
            }
        }
    };
}
search_props! {
    #[prop(default)] handle_ref: Option<super::control_ref::ControlRef<super::search_handles::BaseTypeaheadHandle>>,
    search_source: SearchSource,
    #[doc(hidden)] #[prop(default, rename = "__externalSourceLifetime")] external_source_lifetime: bool,
    #[prop(default)] menu: Option<crate::BaseTypeaheadMenu>,
    #[prop(default)] render_item: Option<ContentRenderer<SearchableItem>>,
    #[prop(default)] placeholder: Option<SharedString>,
    #[prop(default)] has_entries_on_focus: bool,
    #[prop(default=10u32)] max_menu_items: u32,
    #[prop(default)] menu_width: Option<f32>,
    #[prop(default=1u32)] min_query_length: u32,
    #[prop(default)] empty_search_text: Option<NodeContent>,
    #[prop(default)] has_auto_focus: bool,
    #[prop(default)] size: FieldSize,
    #[prop(default=150u32)] debounce_ms: u32,
    #[prop(default)] on_key_down: Option<TextEntryHandler>,
    #[prop(default)] on_focus: Option<TextEntryHandler>,
    #[prop(default)] on_blur: Option<TextEntryHandler>,
}
pub(super) fn should_fetch_query(query: &str, minimum: u32, entries_on_focus: bool) -> bool {
    if query.is_empty() {
        entries_on_focus
    } else {
        query.graphemes(true).take(minimum as usize).count() == minimum as usize
    }
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum TypeaheadEvent {
    #[args(event)]
    Change(Option<SearchableItem>),
    #[args(event)]
    ChangeQuery(SharedString),
    #[args(event)]
    OpenChange(bool),
}

#[derive(Clone, Copy, PartialEq)]
enum MenuRequest {
    Closed,
    List,
    Open,
}

#[derive(Clone, Copy)]
pub(super) struct SearchField {
    pub input: ElementRef,
    pub query: Signal<SharedString>,
    requested: Signal<MenuRequest>,
    pub open_requests: Stored<std::rc::Rc<std::cell::Cell<u64>>>,
    pub focused: Signal<bool>,
    pub composing: Signal<bool>,
}
impl SearchField {
    pub fn new() -> Self {
        Self {
            input: element_ref(),
            query: signal(SharedString::default()),
            requested: signal(MenuRequest::Closed),
            open_requests: stored(Default::default()),
            focused: signal(false),
            composing: signal(false),
        }
    }
    pub fn wants_list(
        self,
        dialog: Memo<bool>,
        disabled: impl Fn() -> bool + 'static,
        eligible: impl Fn() -> bool + 'static,
    ) -> Memo<bool> {
        computed(move || {
            self.requested.get() != MenuRequest::Closed
                && !dialog.get()
                && !disabled()
                && eligible()
        })
    }
    pub fn menu_open(
        self,
        dialog: Memo<bool>,
        disabled: impl Fn() -> bool + 'static,
        wants_list: Memo<bool>,
        suggestions: Suggestions,
    ) -> Memo<bool> {
        let visible = signal(false);
        effect(move || {
            if suggestions.phase.get() == SearchPhase::Cancelled && wants_list.get_untracked() {
                self.close();
            }
        });
        effect(move || {
            let show = if disabled() {
                self.close();
                false
            } else if dialog.get() {
                match self.requested.get() {
                    MenuRequest::Open => true,
                    MenuRequest::List => visible.get_untracked(),
                    MenuRequest::Closed => false,
                }
            } else if wants_list.get() && suggestions.phase.get() == SearchPhase::Deriving {
                // The local callback answers this edit before the list decides to hide.
                visible.get_untracked()
            } else if wants_list.get() && self.query.with(|q| q.is_empty()) {
                // A focus load opens only when it offers a choice. An empty answer
                // ends the request so the next explicit open can fetch again.
                let has_choices = suggestions.rows.with(|items| !items.is_empty());
                if !has_choices && suggestions.settled() {
                    self.close();
                }
                has_choices
            } else {
                wants_list.get()
                    && (visible.get_untracked()
                        || suggestions.settled()
                        || suggestions.rows.with(|items| !items.is_empty()))
            };
            visible.set(show);
        });
        computed(move || visible.get())
    }
    pub fn request_open(self) {
        self.requested.set(MenuRequest::Open);
    }
    pub fn request_list(self, dialog: Memo<bool>) {
        if !dialog.get_untracked() {
            self.requested.set(MenuRequest::List);
        }
    }
    pub fn request_on_focus(self, dialog: Memo<bool>, suggestions: Suggestions) {
        if self.query.with_untracked(|q| q.is_empty()) || !suggestions.unread_source.get() {
            self.request_list(dialog);
        }
    }
    pub fn dismissal(
        self,
        open: Memo<bool>,
        suggestions: Suggestions,
        source: Prop<SearchSource>,
    ) -> impl Fn() + Copy {
        move || {
            let pending = matches!(
                suggestions.phase.get_untracked(),
                SearchPhase::Debouncing | SearchPhase::Loading
            );
            if self.requested.get_untracked() != MenuRequest::Closed
                && !open.get_untracked()
                && pending
            {
                source.get_untracked().cancel();
            }
            self.close();
        }
    }
    pub fn close(self) {
        self.requested.set(MenuRequest::Closed);
    }
}

#[derive(Clone, Copy)]
pub(super) struct ResultList {
    pub state: Suggestions,
    pub list: ElementRef,
    refs: Signal<Vec<ElementRef>>,
    query: Option<Signal<SharedString>>,
    displayed_query: Signal<Option<SharedString>>,
}
impl ResultList {
    pub fn new(state: Suggestions) -> Self {
        Self {
            state,
            list: element_ref(),
            refs: signal(vec![]),
            query: None,
            displayed_query: signal(None),
        }
    }
    pub fn with_query(mut self, query: Signal<SharedString>) -> Self {
        self.query = Some(query);
        let state = self.state;
        let displayed_query = self.displayed_query;
        effect(move || {
            let phase = state.phase.get();
            let has_rows = state.rows.with(|rows| !rows.is_empty());
            if phase == SearchPhase::Settled || (phase == SearchPhase::Failed && has_rows) {
                displayed_query.set(Some(query.get_untracked()));
            }
        });
        effect(move || {
            let has_rows = state.rows.with(|rows| !rows.is_empty());
            if has_rows {
                let phase = state.phase.get_untracked();
                if !matches!(phase, SearchPhase::Debouncing | SearchPhase::Deriving) {
                    displayed_query.set(Some(query.get_untracked()));
                }
            }
        });
        self
    }
    pub fn has_current_rows(self) -> bool {
        match self.query {
            Some(query) => self
                .displayed_query
                .with_untracked(|displayed| displayed.as_ref() == Some(&query.get_untracked())),
            None => true,
        }
    }
    pub fn active_ref(self) -> Option<ElementRef> {
        self.refs
            .with(|rows| rows.get(self.state.active.get()).copied())
    }
    pub fn step(self, forward: bool) {
        self.state.step(forward);
        if let Some(option) = self.active_ref() {
            super::collection_focus::reveal(option);
        }
    }
    pub fn move_to_edge(self, end: bool) {
        if let Some(last) = self
            .state
            .rows
            .with_untracked(|rows| rows.len().checked_sub(1))
        {
            self.state.active.set(if end { last } else { 0 });
            if let Some(option) = self.active_ref() {
                super::collection_focus::reveal(option);
            }
        }
    }
    pub fn choose(self, action: impl FnOnce(SearchableItem)) {
        if let Some(item) = self
            .state
            .rows
            .with_untracked(|rows| rows.get(self.state.active.get_untracked()).cloned())
        {
            action(item);
        }
    }
    pub fn content(
        self,
        label: Prop<SharedString>,
        selected: Prop<Option<SearchableItem>>,
        size: Prop<FieldSize>,
        renderer: Prop<Option<ContentRenderer<SearchableItem>>>,
        empty: Prop<Option<NodeContent>>,
        host: nsh_core::NodeId,
        select: impl Fn(SearchableItem) + Copy + 'static,
    ) -> impl IntoElement {
        scroll()
            .element_ref(&self.list)
            .role(AccessibilityRole::Listbox)
            .label(label)
            .focusable(false)
            .max_h(px(300.))
            .p(px(4.))
            .bg(theme::surface)
            .text_color(theme::portal_foreground)
            .rounded(theme::radius_container)
            .border_1()
            .border_color(theme::portal_border)
            .shadow_lg()
            .child(when(
                move || self.state.is_empty_search(),
                move || {
                    view()
                        .role(AccessibilityRole::Option)
                        .focusable(false)
                        .disabled(true)
                        .p(px(12.))
                        .items_center()
                        .justify_center()
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(16.)))
                        .text_color(theme::secondary_foreground)
                        .child(dynamic(move || {
                            empty
                                .get()
                                .unwrap_or_else(|| local("No results found", "未找到结果").into())
                                .render(host, "emptySearchText")
                        }))
                },
            ))
            .child(dynamic(move || {
                let rows = self.state.rows.get();
                let trailing = self.state.trailing_entries.get();
                let slot_keys = option_slot_keys(&rows, trailing);
                let refs = rows.iter().map(|_| element_ref()).collect::<Vec<_>>();
                self.refs.set(refs.clone());
                let option = |index: usize, item: &SearchableItem| {
                    let node = refs[index];
                    let value = item.clone();
                    let body = if let Some(render) = renderer.get() {
                        render.render_value(host, format!("option:{}", item.id), item.clone())
                    } else {
                        let mut item = item.clone();
                        let scope = slot_keys[index].clone();
                        item.element = item
                            .element
                            .map(|element| element.with_host_scope(host, scope));
                        crate::typeahead_item().item(item).into_element()
                    };
                    let id = item.id.clone();
                    let is_selected = computed(move || {
                        selected.with(|v| v.as_ref().is_some_and(|selected| selected.id == id))
                    });
                    interaction::non_focusable_option_press(
                        view()
                            .element_ref(&node)
                            .role(AccessibilityRole::Option)
                            .label(item.label.clone())
                            .accessibility_state(move || AccessibilityState {
                                selected: is_selected.get(),
                                ..Default::default()
                            })
                            .style_when(
                                move || self.state.active.get() == index,
                                |s| s.bg(theme::neutral),
                            )
                            .style_when(
                                move || is_selected.get(),
                                |s| s.font_weight(FontWeight::MEDIUM),
                            )
                            .px(px(8.))
                            .py(move || {
                                px(match size.get() {
                                    FieldSize::Sm => 4.,
                                    FieldSize::Md => 6.,
                                    FieldSize::Lg => 8.,
                                })
                            })
                            .rounded(theme::radius_element)
                            .on_mouse_move(move |_: &nsh_core::MouseEvent| {
                                self.state.active.set(index)
                            })
                            .style_with(move |s| inline_row(s, effective_rtl()))
                            .items_center()
                            .gap(px(6.))
                            .child(view().flex_1().min_w(px(0.)).child(body))
                            .child(when(
                                move || is_selected.get(),
                                || crate::icon("check").size(crate::IconSize::Sm),
                            )),
                        || false,
                        move |_| select(value.clone()),
                    )
                };
                super::search_groups::grouped_options(
                    &rows,
                    trailing,
                    super::search_groups::suggestion_group,
                    option,
                )
            }))
    }
}

/// Stable, injective slot scopes for `ResultList` rows keyed by semantic identity
/// `(is_trailing, group, item.id, occurrence_within_bucket)` rather than mutable flat index.
fn option_slot_keys(rows: &[SearchableItem], trailing: usize) -> Vec<SharedString> {
    let source_len = rows.len().saturating_sub(trailing);
    let mut seen: std::collections::HashMap<(bool, Option<&str>, &str), usize> =
        std::collections::HashMap::with_capacity(rows.len());
    rows.iter()
        .enumerate()
        .map(|(index, item)| {
            let is_trailing = index >= source_len;
            let group = (!is_trailing).then_some(item.group.as_deref()).flatten();
            let id = item.id.as_ref();
            let entry = seen.entry((is_trailing, group, id)).or_insert(0);
            let occurrence = *entry;
            *entry += 1;
            let section = if is_trailing { "t" } else { "s" };
            match group {
                Some(group) => format!(
                    "option:{section}:g{}:{group}:i{}:{id}:{occurrence}",
                    group.len(),
                    id.len(),
                )
                .into(),
                None => format!("option:{section}:u:i{}:{id}:{occurrence}", id.len()).into(),
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
pub struct BaseTypeaheadApi(ElementRef);

#[methods]
impl BaseTypeaheadApi {
    pub fn focus(&self) {
        self.0.focus();
    }
    pub fn blur(&self) {
        self.0.blur();
    }
}

/// An unstyled combobox and its suggestion layer, for fields that supply their own surround.
#[component(methods = BaseTypeaheadApi)]
pub fn BaseTypeahead(props: BaseTypeaheadProps, cx: Scope<TypeaheadEvent>) -> impl IntoElement {
    let search = SearchField::new();
    cx.methods(BaseTypeaheadApi(search.input));
    render_field(props.control(), cx, search, Some(props))
}

/// A controlled single selection with debounced search, progressive results and keyboard navigation.
#[component]
pub fn Typeahead(props: TypeaheadProps, cx: Scope<TypeaheadEvent>) -> impl IntoElement {
    render_field(props, cx, SearchField::new(), None)
}

fn render_field(
    props: TypeaheadProps,
    cx: Scope<TypeaheadEvent>,
    search: SearchField,
    base: Option<BaseTypeaheadProps>,
) -> AnyElement {
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let bare = base.is_some();
    let raw_group = use_context::<super::input_group::InputGroupState>();
    let input_group = if bare { None } else { raw_group };
    let in_group = input_group.is_some();
    let mut props = props;
    if in_group {
        let requested_size = props.size;
        let requested_disabled = props.is_disabled;
        let effective_size = computed(move || {
            input_group.map_or_else(|| requested_size.get(), |group| group.size.get())
        });
        let effective_disabled = computed(move || {
            requested_disabled.get()
                || input_group.is_some_and(|group| group.disabled.get())
        });
        props.size = Prop::bind(move || effective_size.get());
        props.is_disabled = Prop::bind(move || effective_disabled.get());
    }
    let owner = Owner::current();
    let mounted = std::rc::Rc::new(std::cell::Cell::new(true));
    {
        let mounted = mounted.clone();
        cleanup(move || mounted.set(false));
    }
    let anchor_width = signal(px(0.));
    let external_width = base.as_ref().map(|b| b.anchor_width);
    let external_anchor = base.as_ref().map(|b| b.anchor_ref);
    let focusable_disabled = base.as_ref().map(|b| b.is_focusable_disabled);
    let input_style = base.as_ref().map(|b| b.input_x_style).unwrap_or_default();
    let field = props.field();
    let dialog = crate::BaseTypeaheadMenu::dialog(props.menu);
    let is_dialog = computed(move || dialog.with(Option::is_some));
    let dialog_ref = element_ref();
    let selected_ref = element_ref();
    let token_focused = signal(false);
    let editing = signal(false);
    let token = move || !bare && props.value.get().is_some() && !editing.get();
    effect(move || {
        if !token() {
            token_focused.set(false);
        }
    });
    let return_to = move || if token() { selected_ref } else { search.input };
    effect(move || {
        if props.is_disabled.get() {
            props.search_source.get_untracked().cancel();
        }
    });
    let anchor = if bare { search.input } else { element_ref() };
    let requested = search.wants_list(is_dialog, move || props.is_disabled.get(), move || !token());
    let eligible = move |query: &str| {
        should_fetch_query(
            query,
            props.min_query_length.get(),
            props.has_entries_on_focus.get(),
        )
    };
    let wants_search = computed(move || requested.get() && search.query.with(|q| eligible(q)));
    let typed = signal(false);
    let entries = base.as_ref().map(|base| QueryEntrySource {
        callback: base.query_entries,
        local_only: computed(move || {
            requested.get()
                && !wants_search.get()
                && (typed.get() || search.query.with(|q| !q.is_empty()))
        }),
    });
    let list = ResultList::new(Suggestions::observe(
        props.search_source,
        search.query,
        wants_search,
        props.debounce_ms,
        props.max_menu_items,
        GroupOrder::UngroupedFirst,
        SearchConsumer::Combobox {
            entries,
            eligible: computed(move || {
                !props.is_disabled.get()
                    && !is_dialog.get()
                    && !token()
                    && search.query.with(|q| eligible(q))
            }),
        },
        props.external_source_lifetime,
        |_, _| {},
    ))
    .with_query(search.query);
    let wants_list = computed(move || {
        wants_search.get()
            || (requested.get()
                && (list.state.trailing_entries.get() > 0
                    || (entries.is_some_and(|entries| {
                        entries.local_only.get() && entries.callback.with(Option::is_some)
                    }) && list.state.phase.get() != SearchPhase::Idle)))
    });
    let open = search.menu_open(
        is_dialog,
        move || props.is_disabled.get(),
        wants_list,
        list.state,
    );
    let close = search.dismissal(open, list.state, props.search_source);
    let opener = stored(None::<ElementRef>);
    super::control_ref::ControlRef::install(props.handle_ref, move || {
        use super::search_handles::*;
        BaseTypeaheadHandle(MenuCommands {
            opens: search.open_requests.get(),
            sender: super::callback::UiCommand::new(move |command| match command {
                SearchCommand::Open if !props.is_disabled.get_untracked() => {
                    opener.replace(super::search_handles::focused_opener());
                    search.request_open();
                }
                SearchCommand::Close => {
                    if dialog_ref.node().is_some() {
                        opener
                            .replace(None)
                            .filter(|el| el.node().is_some())
                            .unwrap_or_else(return_to)
                            .focus_back(dialog_ref);
                    }
                    close();
                }
                _ => {}
            }),
        })
    });
    let list_open = computed(move || open.get() && !is_dialog.get());
    list.state.announce_results(list_open, || false);
    let prev = stored(false);
    effect(move || {
        let now = open.get();
        if prev.replace(now) != now {
            cx.emit(TypeaheadEvent::OpenChange(now));
            if !now {
                opener.replace(None);
                props.search_source.get_untracked().cancel_after_event();
            }
        }
    });
    let change_query = move |value: SharedString| {
        if search.query.get_untracked() != value {
            search.query.set(value.clone());
            cx.emit(TypeaheadEvent::ChangeQuery(value));
        }
    };
    let reset = move |focus_token: bool| {
        close();
        editing.set(false);
        change_query(SharedString::default());
        if focus_token && !bare && props.value.get_untracked().is_some() {
            owner.run(|| {
                after_answer(move || {
                    owner.run(|| {
                        after_answer(move || {
                            if !editing.get_untracked() && props.value.get_untracked().is_some() {
                                selected_ref.focus();
                            }
                        });
                    });
                });
            });
        }
    };
    let dismiss = move || {
        if editing.get_untracked() && !open.get_untracked() {
            reset(true);
        } else {
            close();
        }
    };
    let choose = move |item: SearchableItem| {
        if !props.is_disabled.get_untracked() {
            if !list.has_current_rows() {
                if !is_dialog.get_untracked() {
                    search.input.focus();
                }
                return;
            }
            let before = search.open_requests.get().get();
            list.state.forget();
            props.search_source.get_untracked().cancel();
            cx.emit(TypeaheadEvent::Change(Some(item)));
            owner.run(|| {
                after_answer(move || {
                    editing.set(false);
                    typed.set(false);
                    change_query(SharedString::default());
                    if search.open_requests.get().get() == before {
                        close();
                        if bare {
                            search.input.focus();
                        } else {
                            owner.run(|| {
                                after_answer(move || {
                                    if !editing.get_untracked()
                                        && props.value.get_untracked().is_some()
                                    {
                                        selected_ref.focus();
                                    }
                                });
                            });
                        }
                    }
                });
            });
        }
    };
    let edit = move || {
        if !props.is_disabled.get_untracked() {
            let label = props
                .value
                .get_untracked()
                .map(|i| i.label)
                .unwrap_or_default();
            let utf16_len = label.encode_utf16().count() as u32;
            editing.set(true);
            change_query(label);
            search.request_list(is_dialog);
            owner.run(|| {
                after_answer(move || {
                    if !editing.get_untracked() {
                        return;
                    }
                    owner.run(|| {
                        after_answer(move || {
                            if editing.get_untracked() {
                                search.input.focus();
                                search.input.set_selection(0, utf16_len);
                            }
                        });
                    });
                });
            });
        }
    };
    let clear = move || {
        if !props.is_disabled.get_untracked() {
            reset(false);
            cx.emit(TypeaheadEvent::Change(None));
            owner.run(|| {
                after_answer(move || {
                    if props.value.get_untracked().is_none() {
                        search.input.focus();
                    }
                });
            });
        }
    };
    let handle_key = move |key: &KeyEvent, shortcut: bool| {
        let composing = search.composing.get_untracked();
        let event = TextEntryEvent::snapshot(
            None,
            search.query.get_untracked(),
            Some(key),
            composing,
            None,
        );
        let job = props
            .on_key_down
            .get_untracked()
            .map(|cb| cb.call(event.clone()));
        let repeat = key.repeat;
        let key = key.key.clone();
        spawn(async move {
            if let Some(job) = job {
                let _ = job.await;
            }
            if event.default_prevented()
                || composing
                || props.is_disabled.get_untracked()
                || is_dialog.get_untracked()
            {
                return;
            }
            match key.as_ref() {
                "ArrowDown" | "ArrowUp" => {
                    if open.get_untracked() {
                        list.step(key.as_ref() == "ArrowDown");
                    } else if key.as_ref() == "ArrowDown" {
                        list.state.active.set(0);
                        search.request_list(is_dialog);
                    }
                }
                "Escape" => dismiss(),
                "Home" | "End" if open.get_untracked() => {
                    list.move_to_edge(key.as_ref() == "End");
                }
                "Enter" if shortcut && open.get_untracked() && !repeat => list.choose(choose),
                _ => {}
            }
        });
    };
    // Native text fields keep their editing keys. Bind the list's navigation
    // while its input has focus, so these keys reach the same callback on Web and desktop.
    effect(move || {
        if is_dialog.get()
            || !search.focused.get()
            || search.composing.get()
            || props.is_disabled.get()
        {
            return;
        }
        for (binding, key) in [
            ("down", "ArrowDown"),
            ("up", "ArrowUp"),
            ("escape", "Escape"),
            ("return", "Enter"),
            ("home", "Home"),
            ("end", "End"),
        ] {
            let arrow = matches!(key, "ArrowDown" | "ArrowUp");
            if arrow || open.get() || (key == "Escape" && (wants_list.get() || editing.get())) {
                let options = KeyOptions {
                    when: When::Always,
                    for_focus: true,
                    repeat: arrow,
                    ..Default::default()
                };
                on_key_with(binding, options, move |_| {
                    let mut event = KeyEvent::default();
                    event.key = key.into();
                    event.code = key.into();
                    handle_key(&event, true);
                });
            }
        }
    });
    let report_focus = move |handler: Prop<Option<TextEntryHandler>>| {
        if let Some(handler) = handler.get_untracked() {
            let event = TextEntryEvent::snapshot(
                None,
                search.query.get_untracked(),
                None,
                search.composing.get_untracked(),
                None,
            );
            let done = handler.call(event);
            spawn(async move {
                let _ = done.await;
            });
        }
    };
    let input_or_token = move || {
        let is_focusable_disabled = move || {
            if bare {
                focusable_disabled.is_some_and(|p| p.get())
            } else {
                props.is_disabled.get()
            }
        };
        let input_el = input();
        let input_el = if bare { input_el } else { input_el.flex_1() };
        let input_el = input_el
            .element_ref(&search.input)
            .on_layout(move |bounds: &nsh_core::geometry::Bounds<Points>| {
                if bare {
                    anchor_width.set(bounds.size.width);
                }
            })
            .role(AccessibilityRole::Combobox)
            .label(move || field.name())
            .focusable(move || !token())
            .disabled(move || token() || (props.is_disabled.get() && !is_focusable_disabled()))
            .readonly(move || is_focusable_disabled() || token())
            .pointer_events(move || {
                if token() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .project_data("disabled", props.is_disabled)
            .style_when(props.is_disabled, |s| s.cursor(Cursor::Default))
            .style_when(token, |s| s.opacity(0.))
            .text_color(control_foreground)
            .style_with(|s| s.placeholder_color(theme::secondary_foreground))
            .text_size(body_input_font_size)
            .inline_style(move || input_style.get().0)
            .optional_accessibility_description(move || {
                field.description(props.disabled_message.get(), false)
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open.get()),
                has_popup: true,
                busy: list.state.loading(),
                invalid: field.invalid(),
                ..Default::default()
            })
            .accessibility_controls(move || {
                open.get().then(|| {
                    if is_dialog.get() {
                        dialog_ref
                    } else {
                        list.list
                    }
                })
            })
            .accessibility_active_descendant(move || {
                if list_open.get() {
                    list.active_ref()
                } else {
                    None
                }
            })
            .min_w(px(if bare { 60. } else { 0. }))
            .h(move || {
                if bare {
                    props.size.get().height()
                } else {
                    px((props.size.get().height().0 - 2.0).max(16.0))
                }
            })
            .auto_focus(props.has_auto_focus)
            .placeholder(move || {
                if token() {
                    return String::new();
                }
                props
                    .placeholder
                    .get()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| {
                        if bare {
                            local("Search…", "搜索……").to_owned()
                        } else {
                            String::new()
                        }
                    })
            })
            .value(move || search.query.get().to_string())
            .return_key_type(ReturnKeyType::Search)
            .auto_correct(false)
            .auto_fill(AutoFill::Off)
            .submit_behavior(SubmitBehavior::Submit)
            .on_submit(move |_: &str| {
                if !search.composing.get() && list_open.get() {
                    list.choose(choose);
                }
            })
            .on_mouse_up(move |event: &nsh_core::MouseEvent| {
                if event.button == Some(nsh_core::MouseButton::Left)
                    && !props.is_disabled.get_untracked()
                {
                    if token() {
                        edit();
                    } else if search.focused.get_untracked() && !open.get_untracked() {
                        search.request_on_focus(is_dialog, list.state);
                    }
                }
            })
            .on_focus(move || {
                typed.set(false);
                search.focused.set(true);
                if !props.is_disabled.get_untracked() {
                    search.request_on_focus(is_dialog, list.state);
                }
                report_focus(props.on_focus);
            })
            .on_blur({
                let mounted = mounted.clone();
                move || {
                    search.focused.set(false);
                    report_focus(props.on_blur);
                    let mounted = mounted.clone();
                    after_answer(move || {
                        if mounted.get()
                            && !is_dialog.get_untracked()
                            && !search.focused.get_untracked()
                        {
                            if editing.get_untracked() {
                                reset(false);
                            } else {
                                close();
                            }
                        }
                    });
                }
            })
            .on_composition_change(move |e: &nsh_core::element::Composition| {
                search.composing.set(e.composing)
            })
            .on_change(move |v: &str| {
                if props.is_disabled.get_untracked() {
                    return;
                }
                if !eligible(v) {
                    props.search_source.get_untracked().cancel_after_event();
                }
                typed.set(true);
                change_query(v.to_owned().into());
                search.request_list(is_dialog);
            })
            .on_key_down(move |key: &KeyEvent| handle_key(key, false));
        if bare {
            return view()
                .style_with(move |s| inline_row(s, effective_rtl()))
                .items_center()
                .gap(px(4.))
                .child(input_el)
                .child(when(
                    move || list.state.loading(),
                    || super::button::spinner_sized(px(14.), theme::secondary_foreground),
                ))
                .into_element();
        }
        view()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .child(input_el)
            .child(when(token, move || {
                let token_label = move || props.value.get().map(|i| i.label).unwrap_or_default();
                let token_desc = move || {
                    let field_desc = field.description(props.disabled_message.get(), false);
                    let field_lbl = field.name();
                    match (field_lbl.trim().is_empty(), field_desc) {
                        (false, Some(d)) => Some(format!("{field_lbl}. {d}").into()),
                        (false, None) => Some(field_lbl),
                        (true, desc) => desc,
                    }
                };
                let token_ref = element_ref();
                token_ref.on_focus_in(move || token_focused.set(true));
                token_ref.on_focus_out(move || token_focused.set(false));
                view()
                    .element_ref(&token_ref)
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .style_with(move |s| {
                        let s = inline_row(s, effective_rtl());
                        if effective_rtl() {
                            s.right(px(0.))
                        } else {
                            s.left(px(0.))
                        }
                    })
                    .max_w(relative(1.))
                    .items_center()
                    .on_key_down(move |key: &KeyEvent| {
                        if props.is_disabled.get_untracked() {
                            return;
                        }
                        if matches!(key.key.as_ref(), "Backspace" | "Delete") {
                            if props.has_clear.get_untracked() {
                                clear();
                            } else {
                                edit();
                            }
                        }
                    })
                    .child(with_token_context(
                        TokenNamingContext {
                            action_name: Prop::bind(token_label),
                            remove_name: Prop::bind(token_label),
                            description: Prop::bind(token_desc),
                            action_ref: Some(selected_ref),
                            has_popup: Prop::new(false),
                            expanded: Prop::new(None),
                        },
                        move || {
                            crate::token()
                                .label(token_label)
                                .size(move || match props.size.get() {
                                    FieldSize::Sm => ButtonSize::Sm,
                                    FieldSize::Md => ButtonSize::Md,
                                    FieldSize::Lg => ButtonSize::Lg,
                                })
                                .is_disabled(props.is_disabled)
                                .click_handler(Some(ButtonClickHandler::new(move |_| edit())))
                                .into_element()
                        },
                    ))
            }))
            .into_element()
    };
    let popup = move || {
        super::typeahead_menu::menu_surface(
            props.menu,
            dialog,
            list.state,
            search.query,
            anchor,
            external_anchor,
            Prop::bind(move || {
                external_width
                    .and_then(|w| w.get())
                    .map(px)
                    .unwrap_or_else(|| anchor_width.get())
            }),
            props.menu_width,
            dialog_ref,
            opener,
            return_to,
            cx.__host(),
            move || {
                list.content(
                    props.label,
                    props.value,
                    props.size,
                    props.render_item,
                    props.empty_search_text,
                    cx.__host(),
                    choose,
                )
            },
            close,
            move || open.get(),
        )
    };
    if bare {
        return super::media_theme::restore_media_theme_scope(outer_media, move || {
            view()
                .flex_col()
                .min_w(px(0.))
                .role(move || {
                    if focusable_disabled.is_some_and(|p| p.get()) {
                        AccessibilityRole::Group
                    } else {
                        AccessibilityRole::None
                    }
                })
                .disabled(move || focusable_disabled.is_some_and(|p| p.get()))
                .child(input_or_token())
                .child(popup())
                .into_element()
        });
    }
    let effective_size = computed(move || props.size.get());
    super::media_theme::restore_media_theme_scope(outer_media, move || {
        let field_focused = move || search.focused.get() || (token() && token_focused.get());
        let control = interaction::non_button_pointer_activate(
            view()
                .element_ref(&anchor)
                .app_class(move || in_group.then(super::field::input_group_item_class))
                .on_layout(move |bounds: &nsh_core::geometry::Bounds<Points>| {
                    anchor_width.set(bounds.size.width)
                })
                .style_with(move |s| inline_row(s, effective_rtl()))
                .items_center()
                .min_w(px(0.))
                .style_when(move || in_group, |s| s.flex_1())
                .min_h(move || props.size.get().height())
                .gap(px(6.))
                .px(px(8.))
                .z_index(1)
                .border_1()
                .rounded(theme::radius_element)
                .border_color(move || field.status_color())
                .bg(control_surface)
                .text_color(control_foreground)
                .project_data("disabled", props.is_disabled)
                .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
                .hover(move |s| {
                    s.inset_ring(move || {
                        if field_focused() || !props.is_disabled.get() {
                            px(2.)
                        } else {
                            px(0.)
                        }
                    })
                    .inset_ring_color(move || {
                        if field_focused() {
                            accent_muted()
                        } else {
                            hover_inset_ring_color(field.status.get())
                        }
                    })
                })
                .style_when(field_focused, |s| {
                    s.z_index(2)
                        .border_color(move || {
                            if field.status.get().is_some() {
                                field.status_color()
                            } else {
                                theme::accent()
                            }
                        })
                        .inset_ring(px(2.))
                        .inset_ring_color(accent_muted)
                })
                .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
                .style_when(props.is_disabled, |s| s.cursor(Cursor::Default))
                .tooltip(tip(move || {
                    if props.is_disabled.get() {
                        props.disabled_message.get().unwrap_or_default()
                    } else {
                        SharedString::default()
                    }
                }))
                .child(when(
                    move || props.start_icon.get().is_some(),
                    move || {
                        secondary_icon_slot()
                            .content(props.start_icon)
                            .host(cx.__host())
                            .key_name("startIcon")
                    },
                ))
                .child(input_or_token())
                .child(when(
                    move || list.state.loading(),
                    || super::button::spinner_sized(px(14.), theme::secondary_foreground),
                ))
                .child(when(
                    move || {
                        props.has_clear.get()
                            && props.value.get().is_some()
                            && !props.is_disabled.get()
                    },
                    move || {
                        input_clear_button(
                            move || format!("{} {}", local("Clear", "清除"), field.label.get()),
                            clear,
                        )
                    },
                ))
                .child(field.indicator())
                .child(popup())
                .child(when(
                    move || {
                        !open.get()
                            && editing.get()
                            && search.focused.get()
                            && !search.composing.get()
                            && !props.is_disabled.get()
                            && !is_dialog.get()
                    },
                    move || {
                        nsh_core::element::overlay()
                            .escape_only(true)
                            .w(px(0.))
                            .h(px(0.))
                            .pointer_events(PointerEvents::None)
                            .on_cancel(move || {
                                let mut event = KeyEvent::default();
                                event.key = "Escape".into();
                                event.code = "Escape".into();
                                handle_key(&event, true);
                            })
                    },
                )),
            move || props.is_disabled.get() || !token(),
            move |_| edit(),
        );
        if in_group {
            control.into_element()
        } else {
            field
                .wrap_sized(
                    control,
                    move || {
                        if token() {
                            edit()
                        } else {
                            search.input.focus()
                        }
                    },
                    None,
                    FieldLabelIds::default(),
                    cx.__host(),
                    effective_size,
                )
                .into_element()
        }
    })
}
