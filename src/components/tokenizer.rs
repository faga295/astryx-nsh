mod sheet;

use super::{
    field::{
        FieldLabelIds, accent_muted, body_input_font_size, control_foreground, control_surface,
        effective_rtl, field_props, hover_inset_ring_color, inline_row, input_clear_button, local,
        secondary_icon_slot, tip,
    },
    interaction::{self, DisabledTabStop, FocusRingTone},
    search_groups::GroupOrder,
    search_source::{SearchConsumer, SearchPhase, Suggestions},
    typeahead::{ResultList, SearchField},
};
use crate::{
    ButtonClickHandler, ButtonSize, ContentRenderer, FieldSize, NodeContent, PairRenderer,
    SearchSource, SearchableItem, SyncCallbackProp, UiAction, theme,
};
use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::{
    AccessibilityState, LineHeight, SubmitBehavior, element::input, keymap::When, prelude::*,
};
use std::{collections::HashSet, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum TokenizerChangeType {
    Add,
    Create,
    Remove,
    Reorder,
}
/// How selected tokens use the available width outside keyboard focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TokenizerOverflowBehavior {
    #[default]
    None,
    #[prop(rename = "unfocusedInline")]
    UnfocusedInline,
    #[prop(rename = "unfocusedLayer")]
    UnfocusedLayer,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TokenizerChange {
    pub r#type: TokenizerChangeType,
    pub item: Option<SearchableItem>,
}
impl JsValue for TokenizerChange {
    fn ts_type(t: &mut TsTypes) -> String {
        <SearchableItem as JsValue>::ts_type(t);
        <TokenizerChangeType as JsValue>::ts_type(t);
        t.declare("TokenizerChange", |_| "export type TokenizerChange<T extends SearchableItem = SearchableItem> = {type: 'add'; item: T} | {type: 'create'; item: T} | {type: 'remove'; item: T} | {type: 'reorder'};".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let kind = TokenizerChangeType::from_js(v.field("type")?.get())?;
        let item = match kind {
            TokenizerChangeType::Reorder => None,
            _ => Some(SearchableItem::from_js(v.field("item")?.get())?),
        };
        Ok(Self { r#type: kind, item })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(host, host.new_object()?);
        host.set_field(obj.get().raw(), "type", self.r#type.to_js(host)?.into_raw())?;
        if self.r#type != TokenizerChangeType::Reorder {
            let item = self
                .item
                .as_ref()
                .ok_or_else(|| PropError("Tokenizer change requires an item".into()))?;
            host.set_field(obj.get().raw(), "item", item.to_js(host)?.into_raw())?;
        }
        Ok(obj)
    }
}
#[derive(Clone)]
pub(super) struct Removable(pub Rc<dyn Fn(&SearchableItem) -> bool>);

#[derive(Clone, Copy)]
pub(super) struct ClearAllMessage(pub fn(bool) -> &'static str);

/// Internal context supplied by `PowerSearch` when `isReadOnly` is true so `Tokenizer`
/// blocks edits and suggestions without dimming to `0.5` or announcing `"Disabled"`.
#[derive(Clone, Copy)]
pub(super) struct ReadOnlyTokenizer(pub Prop<bool>);

pub(super) fn edit_message(label: &str, kind: TokenizerChangeType) -> String {
    let prefix = if kind == TokenizerChangeType::Remove {
        local("Removed ", "已移除 ")
    } else {
        local("Added ", "已添加 ")
    };
    format!("{prefix}{label}")
}

field_props!(TokenizerProps {
    /// Display inline suggestions, a selection sheet, or choose by pointer and window size.
    #[prop(default=crate::PopoverPresentation::Adaptive)] pub presentation:Prop<crate::PopoverPresentation>,
    pub handle_ref: Prop<Option<super::control_ref::ControlRef<super::search_handles::TokenizerHandle>>>,
    pub value:Prop<Vec<SearchableItem>>,
    pub search_source:Prop<SearchSource>,
    #[doc(hidden)] #[prop(default, rename = "__externalSourceLifetime")] pub external_source_lifetime:Prop<bool>,
    pub on_change:Prop<Option<SyncCallbackProp<(Vec<SearchableItem>,TokenizerChange)>>>,
    /// Customize the role, accessible name and contents of the suggestion popup.
    pub menu:Prop<Option<crate::BaseTypeaheadMenu>>,
    pub render_item:Prop<Option<ContentRenderer<SearchableItem>>>,
    pub render_token:Prop<Option<PairRenderer<SearchableItem,UiAction>>>,
    /// Fold tokens to one row while the field is unfocused.
    #[prop(default)] pub token_overflow_behavior:Prop<TokenizerOverflowBehavior>,
    pub on_focus: Prop<Option<crate::TextEntryHandler>>,
    pub on_blur: Prop<Option<crate::TextEntryHandler>>,
    pub max_entries:Prop<Option<u32>>,
    pub html_name:Prop<Option<SharedString>>,
    pub placeholder:Prop<Option<SharedString>>,
    #[prop(default)] pub has_entries_on_focus:Prop<bool>,
    #[prop(default=10u32)] pub max_menu_items:Prop<u32>,
    pub menu_width:Prop<Option<f32>>,
    #[prop(default=1u32)] pub min_query_length:Prop<u32>,
    pub empty_search_text:Prop<Option<NodeContent>>,
    pub disabled_message:Prop<Option<SharedString>>,
    #[prop(default)] pub has_clear:Prop<bool>,
    pub start_icon:Prop<Option<NodeContent>>,pub end_content:Prop<Option<NodeContent>>,
    #[prop(default)] pub has_auto_focus:Prop<bool>,
    #[prop(default)] pub size:Prop<FieldSize>,
    #[prop(default=150u32)] pub debounce_ms:Prop<u32>,
    #[prop(default)] pub has_create:Prop<bool>,
});
#[derive(Clone, Debug, PartialEq, Event)]
pub enum TokenizerEvent {
    #[args(event)]
    ChangeQuery(SharedString),
    #[args(event)]
    OpenChange(bool),
}
#[derive(Clone, Copy)]
pub struct TokenizerApi {
    input: ElementRef,
    placeholder: ElementRef,
    folded_layer: Memo<bool>,
    sheet_mode: Memo<bool>,
    disabled: Prop<bool>,
    suppress_focus_open: Stored<bool>,
}
impl TokenizerApi {
    pub(crate) fn focus_quiet(&self) {
        self.suppress_focus_open.replace(true);
        self.focus();
    }
}
#[methods]
impl TokenizerApi {
    pub fn focus(&self) {
        if self.sheet_mode.get_untracked() {
            self.placeholder.focus();
        } else if !self.disabled.get_untracked() {
            if self.folded_layer.get_untracked() {
                self.placeholder.focus();
            } else {
                self.input.focus();
            }
        }
    }
    pub fn blur(&self) {
        self.input.blur();
        if self.sheet_mode.get_untracked() || self.folded_layer.get_untracked() {
            self.placeholder.blur();
        }
    }
}
/// Edit a controlled sequence of tokens using a shared, cancellable suggestion source.
#[component(methods = TokenizerApi)]
pub fn Tokenizer(props: TokenizerProps, cx: Scope<TokenizerEvent>) -> impl IntoElement {
    let owner = Owner::current();
    let input_group = use_context::<super::input_group::InputGroupState>();
    let in_group = input_group.is_some();
    let mut props = props;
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
    let search = SearchField::new();
    let suppress_focus_open = stored(false);
    let anchor = element_ref();
    let anchor_width = signal(px(0.));
    let placeholder = element_ref();
    let sheet_open = signal(false);
    let sheet_mode = computed(move || {
        sheet_open.get()
            || match props.presentation.get() {
                crate::PopoverPresentation::BottomSheet => true,
                crate::PopoverPresentation::Popover => false,
                crate::PopoverPresentation::Adaptive => super::popover::compact_touch_viewport(),
            }
    });
    let focus_field = move || {
        if sheet_mode.get_untracked() {
            placeholder.focus();
        } else {
            search.input.focus();
        }
    };
    let restore_sheet_focus = move || owner.run(|| after_answer(focus_field));
    let field = props.field();
    let announce = super::announcements::polite();
    let mounted = std::rc::Rc::new(std::cell::Cell::new(true));
    {
        let mounted = mounted.clone();
        cleanup(move || mounted.set(false));
    }
    let clear_words = use_context::<ClearAllMessage>();
    let read_only_ctx = use_context::<ReadOnlyTokenizer>();
    let is_read_only = move || read_only_ctx.is_some_and(|r| r.0.get());
    let is_frozen = move || props.is_disabled.get() || is_read_only();
    let lock = stored(use_context::<Removable>());
    let removable =
        move |item: &SearchableItem| lock.with(|r| r.as_ref().is_none_or(|r| (r.0)(item)));
    let full = computed(move || {
        props
            .max_entries
            .get()
            .is_some_and(|n| props.value.with(|v| v.len() >= n as usize))
    });
    let dialog = crate::BaseTypeaheadMenu::dialog(props.menu);
    let is_dialog = computed(move || dialog.with(Option::is_some));
    let dialog_ref = element_ref();
    let unavailable = move || sheet_mode.get() || is_frozen() || full.get();
    effect(move || {
        if is_frozen() && !sheet_mode.get() && !full.get() {
            props.search_source.get_untracked().cancel();
        }
    });
    let eligible = move |query: &str| {
        super::typeahead::should_fetch_query(
            query,
            props.min_query_length.get(),
            props.has_entries_on_focus.get(),
        )
    };
    let below_minimum = computed(move || search.query.with(|q| !q.is_empty() && !eligible(q)));
    let wants_search = search.wants_list(is_dialog, unavailable, move || {
        search.query.with(|q| eligible(q))
    });
    let selected_ids = computed(move || {
        props
            .value
            .with(|items| items.iter().map(|item| item.id.clone()).collect::<Vec<_>>())
    });
    let refresh = signal(0u64);
    let published = signal(0u64);
    let results = Suggestions::observe(
        props.search_source,
        search.query,
        wants_search,
        props.debounce_ms,
        Prop::new(u32::MAX),
        GroupOrder::Source,
        SearchConsumer::Tokenizer {
            selected_ids,
            refresh,
            published,
            full,
            eligible: computed(move || {
                !unavailable() && !is_dialog.get() && search.query.with(|q| eligible(q))
            }),
        },
        props.external_source_lifetime,
        |_, _| {},
    );
    let filtered = Suggestions {
        rows: signal(vec![]),
        active: signal(0),
        ..results
    };
    let synthetic = signal(None::<SharedString>);
    let displayed_read = stored(0);
    effect(move || {
        let values = props.value.get();
        let short = below_minimum.get();
        let mut rows = if short { vec![] } else { results.rows.get() };
        rows.retain(|item| !values.iter().any(|v| v.id == item.id));
        rows.truncate(props.max_menu_items.get() as usize);
        let q = search.query.get();
        let trimmed = q.trim();
        let normalized = trimmed.to_lowercase();
        let can_derive = match results.phase.get() {
            SearchPhase::Settled => true,
            SearchPhase::Failed => !rows.is_empty(),
            _ => false,
        };
        let can_create = props.has_create.get()
            && !full.get()
            && (short || can_derive)
            && !trimmed.is_empty()
            && !values
                .iter()
                .any(|item| item.id.as_ref() == trimmed || item.label.to_lowercase() == normalized)
            && !rows
                .iter()
                .any(|item| item.label.to_lowercase() == normalized);
        GroupOrder::UngroupedFirst.arrange(&mut rows);
        let mut id = None;
        if can_create {
            let mut key = format!("__xds_create__{trimmed}");
            while rows.iter().any(|entry| entry.id.as_ref() == key) {
                key.push('_');
            }
            let key: SharedString = key.into();
            id = Some(key.clone());
            rows.push(SearchableItem {
                id: key,
                label: format!(r#"{} "{trimmed}""#, local("Create", "创建")).into(),
                auxiliary_data: Some(serde_json::json!({"__createdValue":trimmed}).into()),
                ..Default::default()
            });
        }
        synthetic.set(id);
        filtered.replace_rows(rows);
        let read = published.get();
        if displayed_read.replace(read) != read {
            filtered.active.set(0);
        }
    });
    let list = ResultList::new(filtered);
    let wants_list = search.wants_list(is_dialog, unavailable, move || {
        wants_search.get() || (below_minimum.get() && synthetic.get().is_some())
    });
    let open = search.menu_open(is_dialog, unavailable, wants_list, filtered);
    let close = search.dismissal(open, filtered, props.search_source);
    let list_open = computed(move || open.get() && !is_dialog.get());
    filtered.announce_results(list_open, move || synthetic.get_untracked().is_some());
    let kept_picks = stored(HashSet::<SharedString>::new());
    let closing_pick = stored(false);
    let previous_ids = stored(selected_ids.get_untracked());
    effect(move || {
        let ids = selected_ids.get();
        if previous_ids.replace(ids.clone()) == ids {
            return;
        }
        // A value removed again during a slow reload can return only in a new answer.
        results.rows.update(|rows| {
            rows.truncate(props.max_menu_items.get_untracked() as usize);
            rows.retain(|row| !ids.contains(&row.id));
        });
        let pending = kept_picks.replace(Default::default());
        if !pending.is_empty() {
            if !ids.iter().any(|id| pending.contains(id))
                || results.rows.with_untracked(Vec::is_empty)
            {
                results.forget();
                close();
            }
            return;
        }
        if closing_pick.get() {
            return;
        }
        let debouncing = results.phase.get_untracked() == SearchPhase::Debouncing;
        if !wants_search.get_untracked() || (!list_open.get_untracked() && !debouncing) {
            results.forget();
            if wants_search.get_untracked() && results.phase.get_untracked() == SearchPhase::Loading
            {
                search.close();
            }
            return;
        }
        if search.query.with_untracked(|q| q.is_empty())
            && results.rows.with_untracked(Vec::is_empty)
        {
            results.forget();
            close();
            return;
        }
        refresh.update(|version| *version = version.wrapping_add(1));
    });
    let opener = stored(None::<ElementRef>);
    let previous = stored(false);
    effect(move || {
        let now = open.get();
        if previous.replace(now) != now {
            cx.emit(TokenizerEvent::OpenChange(now));
            if !now {
                opener.replace(None);
                kept_picks.with(HashSet::clear);
                props.search_source.get_untracked().cancel_after_event();
            }
        }
    });
    let query = move |q: SharedString| {
        if search.query.get_untracked() != q {
            kept_picks.with(HashSet::clear);
            search.query.set(q.clone());
            cx.emit(TokenizerEvent::ChangeQuery(q));
        }
    };
    let emit = move |items: Vec<SearchableItem>, kind, item, done: Box<dyn FnOnce()>| {
        if let Some(handler) = props.on_change.get_untracked() {
            let job = handler.call((
                items,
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
                    done();
                })
            });
        } else {
            done();
        }
    };
    let remove = move |id: &SharedString, _from_token: bool| {
        if props.is_disabled.get_untracked() || read_only_ctx.is_some_and(|r| r.0.get_untracked()) {
            return;
        }
        let mut values = props.value.get_untracked();
        if let Some(index) = values.iter().position(|i| &i.id == id && removable(i)) {
            let item = values.remove(index);
            let words = edit_message(&item.label, TokenizerChangeType::Remove);
            emit(
                values,
                TokenizerChangeType::Remove,
                item,
                Box::new(move || {
                    suppress_focus_open.replace(true);
                    focus_field();
                }),
            );
            announce(words);
        }
    };
    let choose = move |item: SearchableItem| {
        if props.is_disabled.get_untracked()
            || read_only_ctx.is_some_and(|r| r.0.get_untracked())
            || full.get_untracked()
        {
            return;
        }
        let mut values = props.value.get_untracked();
        let (kind, item) = if synthetic.get_untracked().as_ref() == Some(&item.id) {
            let label: SharedString = search.query.get_untracked().trim().to_owned().into();
            (
                TokenizerChangeType::Create,
                SearchableItem {
                    id: label.clone(),
                    label,
                    ..Default::default()
                },
            )
        } else {
            (TokenizerChangeType::Add, item)
        };
        if values.iter().any(|i| i.id == item.id) {
            return;
        }
        let words = edit_message(&item.label, kind);
        let next = if props.has_entries_on_focus.get_untracked()
            && search.query.with_untracked(|q| q.is_empty())
            && list_open.get_untracked()
            && results.phase.get_untracked() == SearchPhase::Settled
        {
            filtered.rows.with_untracked(|rows| {
                let index = rows.iter().position(|row| row.id == item.id)?;
                if index + 1 < rows.len() {
                    Some(index + 1)
                } else {
                    index.checked_sub(1)
                }
            })
        } else {
            None
        };
        if let Some(index) = next {
            kept_picks.with(|ids| ids.insert(item.id.clone()));
            filtered.active.set(index);
        } else {
            closing_pick.replace(true);
            kept_picks.with(HashSet::clear);
            results.forget();
            props.search_source.get_untracked().cancel();
        }
        values.push(item.clone());
        let before = search.open_requests.get().get();
        emit(
            values,
            kind,
            item,
            Box::new(move || {
                closing_pick.replace(false);
                query("".into());
                if next.is_none() && search.open_requests.get().get() == before {
                    close();
                }
                if !is_dialog.get_untracked() {
                    search.input.focus();
                }
            }),
        );
        announce(words);
    };
    let backspace = move || {
        if search.query.get_untracked().is_empty()
            && let Some(last) = props.value.with_untracked(|v| v.last().cloned())
        {
            remove(&last.id, false);
        }
    };
    effect(move || {
        if !search.focused.get() || search.composing.get() || is_frozen() {
            return;
        }
        let opts = || KeyOptions {
            when: When::Always,
            for_focus: true,
            ..Default::default()
        };
        if search.query.with(|q| q.is_empty()) {
            on_key_with("backspace", opts(), move |_| backspace());
        }
        if !list_open.get()
            && !is_dialog.get()
            && !full.get()
            && (props.has_entries_on_focus.get() || search.query.with(|q| !q.is_empty()))
        {
            on_key_with("down", opts(), move |_| {
                filtered.active.set(0);
                search.request_list(is_dialog);
            });
        }
        if list_open.get() {
            for (key, down) in [("down", true), ("up", false)] {
                on_key_with(key, opts(), move |_| list.step(down));
            }
            on_key_with("home", opts(), move |_| list.move_to_edge(false));
            on_key_with("end", opts(), move |_| list.move_to_edge(true));
        }
        if list_open.get()
            || matches!(
                results.phase.get(),
                SearchPhase::Debouncing | SearchPhase::Loading
            )
        {
            on_key_with("escape", opts(), move |_| close());
        }
    });
    let clear = move || {
        let values = props.value.get_untracked();
        if props.is_disabled.get_untracked() || read_only_ctx.is_some_and(|r| r.0.get_untracked()) {
            return;
        }
        if let Some(last) = values.iter().rfind(|v| removable(v)).cloned() {
            let kept: Vec<_> = values.into_iter().filter(|v| !removable(v)).collect();
            let words = clear_words.map_or_else(
                || local("All items removed", "已移除全部项"),
                |message| (message.0)(!kept.is_empty()),
            );
            emit(
                kept,
                TokenizerChangeType::Remove,
                last,
                Box::new(move || {
                    suppress_focus_open.replace(true);
                    focus_field();
                }),
            );
            announce(words.into());
        }
    };
    let wrapper = element_ref();
    let in_field = signal(false);
    let in_layer = signal(false);
    let layer_open = signal(false);
    let width = signal(px(0.));
    let height = signal(px(0.));
    let layer_mode = move || {
        !sheet_mode.get()
            && props.token_overflow_behavior.get() == TokenizerOverflowBehavior::UnfocusedLayer
    };
    effect(move || {
        if !layer_mode() || props.is_disabled.get() {
            layer_open.set(false);
        }
    });
    let api = TokenizerApi {
        input: search.input,
        placeholder,
        sheet_mode,
        folded_layer: computed(move || layer_mode() && !layer_open.get()),
        disabled: props.is_disabled,
        suppress_focus_open,
    };
    cx.methods(api);
    super::control_ref::ControlRef::install(props.handle_ref, move || {
        use super::search_handles::*;
        TokenizerHandle(MenuCommands {
            opens: search.open_requests.get(),
            sender: super::callback::UiCommand::new(move |command| match command {
                SearchCommand::Focus => api.focus(),
                SearchCommand::Blur => api.blur(),
                SearchCommand::Open
                    if !sheet_mode.get_untracked()
                        && !props.is_disabled.get_untracked()
                        && !full.get_untracked() =>
                {
                    opener.replace(super::search_handles::focused_opener());
                    if layer_mode() {
                        api.focus();
                    }
                    search.request_open();
                }
                SearchCommand::Close if !sheet_mode.get_untracked() => {
                    if dialog_ref.node().is_some() {
                        opener
                            .replace(None)
                            .filter(|el| el.node().is_some())
                            .unwrap_or(search.input)
                            .focus_back(dialog_ref);
                    }
                    close();
                }
                _ => {}
            }),
        })
    });
    let folded = move || {
        props.token_overflow_behavior.get() != TokenizerOverflowBehavior::None
            && (layer_mode() || !in_field.get())
            && !in_layer.get()
            && !layer_open.get()
            && props.value.with(|items| !items.is_empty())
    };
    let reported_focus = stored(false);
    let report = move |focused| {
        if reported_focus.replace(focused) == focused {
            return;
        }
        let handler = if focused {
            props.on_focus
        } else {
            props.on_blur
        };
        if let Some(handler) = handler.get_untracked() {
            let event = crate::TextEntryEvent::snapshot(
                props.html_name.get_untracked(),
                search.query.get_untracked(),
                None,
                search.composing.get_untracked(),
                None,
            );
            let done = handler.call(event);
            owner.run(|| {
                spawn(async move {
                    let _ = done.await;
                })
            });
        }
    };
    let leave = move || {
        after_answer(move || {
            if !sheet_open.get_untracked()
                && !(is_dialog.get_untracked() && open.get_untracked())
                && !in_field.get_untracked()
                && !in_layer.get_untracked()
            {
                layer_open.set(false);
                report(false);
            }
        })
    };
    let open_layer = move || {
        if !props.is_disabled.get_untracked()
            && !read_only_ctx.is_some_and(|r| r.0.get_untracked())
            && !layer_open.get_untracked()
        {
            layer_open.set(true);
            after_answer(move || search.input.focus());
        }
    };
    wrapper.on_focus_in(move || {
        in_field.set(true);
        report(true);
    });
    wrapper.on_focus_out(move || {
        in_field.set(false);
        leave();
    });
    let editor = element_ref();
    editor.on_focus_in(move || {
        in_layer.set(true);
        report(true);
    });
    editor.on_focus_out(move || {
        in_layer.set(false);
        leave();
    });
    let token = move |item: SearchableItem| {
        let id = item.id.clone();
        if let Some(render) = props.render_token.get() {
            let action = UiAction::new(move || remove(&id, true));
            return render.render(cx.__host(), format!("token:{}", item.id), item, action);
        }
        let can_remove = !is_frozen() && removable(&item);
        crate::token()
            .label(item.label)
            .is_disabled(props.is_disabled)
            .size(move || match props.size.get() {
                FieldSize::Sm => ButtonSize::Sm,
                FieldSize::Md => ButtonSize::Md,
                FieldSize::Lg => ButtonSize::Lg,
            })
            .remove_handler(can_remove.then(|| ButtonClickHandler::new(move |_| remove(&id, true))))
            .into_element()
    };
    let render_tokens = move || {
        let entries = props.value.get();
        if folded() {
            let children = entries
                .into_iter()
                .map(|item| NodeContent::new(move || token(item.clone())))
                .collect();
            let count = ContentRenderer::new(|hidden: &Vec<crate::OverflowItem>| {
                text(format!("+{} {}", hidden.len(), local("more", "项")))
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .px(px(4.))
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(16.)))
                    .text_color(theme::secondary_foreground)
            });
            return vec![
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        crate::overflow_list()
                            .children(NodeContent::List(children))
                            .gap(crate::SpacingStep::from(1.))
                            .behavior(crate::OverflowBehavior::ObserveParent)
                            .overflow_renderer(Some(count)),
                    )
                    .into_element(),
            ];
        }
        entries.into_iter().map(token).collect::<Vec<_>>()
    };
    let frame = move || {
        view()
            .app_class(move || in_group.then(super::field::input_group_item_class))
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(4.))
            .min_h(move || props.size.get().height())
            .min_w(px(0.))
            .py(px(3.))
            .px(px(6.))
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
                    if search.focused.get() || in_field.get() || !props.is_disabled.get() {
                        px(2.)
                    } else {
                        px(0.)
                    }
                })
                .inset_ring_color(move || {
                    if search.focused.get() {
                        accent_muted()
                    } else {
                        hover_inset_ring_color(field.status.get())
                    }
                })
            })
            .style_when(move || search.focused.get(), |s| {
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
    };
    let control = move || {
        let token_track = view()
            .flex_1()
            .min_w(px(0.))
            .style_with(move |s| inline_row(s, effective_rtl()))
            .style_when(move || !folded(), |s| s.flex_wrap())
            .items_center()
            .gap(px(4.))
            .child(when(
                move || props.start_icon.get().is_some(),
                move || {
                    secondary_icon_slot()
                        .content(props.start_icon)
                        .host(cx.__host())
                        .key_name("startIcon")
                },
            ))
            .child(dynamic(render_tokens))
            .child(
                input()
                    .element_ref(&search.input)
                    .role(AccessibilityRole::Combobox)
                    .label(move || field.name())
                    .focusable(true)
                    .readonly(is_frozen)
                    .project_data("disabled", props.is_disabled)
                    .style_when(props.is_disabled, |s| s.cursor(Cursor::Default))
                    .auto_focus(move || props.has_auto_focus.get() || layer_open.get())
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(open.get()),
                        has_popup: !is_read_only(),
                        busy: filtered.loading(),
                        invalid: field.invalid(),
                        ..Default::default()
                    })
                    .optional_accessibility_description(move || {
                        field.description(props.disabled_message.get(), is_read_only())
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
                        list_open.get().then(|| list.active_ref()).flatten()
                    })
                    .min_w(move || {
                        if props.value.with(|v| v.is_empty())
                            || !search.query.with(|q| q.is_empty())
                            || search.focused.get()
                        {
                            px(36.)
                        } else {
                            px(8.)
                        }
                    })
                    .flex_1()
                    .style_when(folded, |s| s.flex_grow(0.).w(px(36.)))
                    .h(move || px((props.size.get().height().0 - 8.0).max(20.0)))
                    .text_size(body_input_font_size)
                    .text_color(control_foreground)
                    .style_with(|s| s.placeholder_color(theme::secondary_foreground))
                    .placeholder(move || {
                        if props.value.with(|v| v.is_empty()) {
                            props.placeholder.get().unwrap_or_default().to_string()
                        } else {
                            String::new()
                        }
                    })
                    .value(move || search.query.get().to_string())
                    .on_mouse_up(move |event: &nsh_core::MouseEvent| {
                        if event.button == Some(nsh_core::MouseButton::Left)
                            && search.focused.get_untracked()
                            && !open.get_untracked()
                            && !full.get_untracked()
                            && !props.is_disabled.get_untracked()
                            && !read_only_ctx.is_some_and(|r| r.0.get_untracked())
                        {
                            search.request_on_focus(is_dialog, results);
                        }
                    })
                    .on_focus(move || {
                        search.focused.set(true);
                        if !props.is_disabled.get_untracked()
                            && !read_only_ctx.is_some_and(|r| r.0.get_untracked())
                            && !full.get_untracked()
                            && !suppress_focus_open.replace(false)
                        {
                            search.request_on_focus(is_dialog, results);
                        }
                    })
                    .on_blur({
                        let mounted = mounted.clone();
                        move || {
                            search.focused.set(false);
                            let mounted = mounted.clone();
                            after_answer(move || {
                                if mounted.get()
                                    && !is_dialog.get_untracked()
                                    && !search.focused.get_untracked()
                                {
                                    close();
                                }
                            });
                        }
                    })
                    .on_change(move |s: &str| {
                        if props.is_disabled.get_untracked()
                            || read_only_ctx.is_some_and(|r| r.0.get_untracked())
                        {
                            return;
                        }
                        if !eligible(s) || full.get_untracked() {
                            props.search_source.get_untracked().cancel_after_event();
                        }
                        query(s.to_owned().into());
                        if !full.get_untracked() {
                            search.request_list(is_dialog);
                        }
                    })
                    .on_composition_change(move |e: &nsh_core::element::Composition| {
                        search.composing.set(e.composing)
                    })
                    .submit_behavior(SubmitBehavior::Submit)
                    .on_submit(move |_: &str| {
                        if list_open.get() && !search.composing.get() {
                            list.choose(choose);
                        }
                    }),
            );
        let end_lane = view()
            .flex_shrink_0()
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(4.))
            .child(super::chat::slot(
                props.end_content,
                cx.__host(),
                "endContent",
            ))
            .child(when(
                move || filtered.loading(),
                || super::button::spinner_sized(px(14.), theme::secondary_foreground),
            ))
            .child(when(
                move || {
                    props.has_clear.get()
                        && !is_frozen()
                        && props.value.with(|v| v.iter().any(removable))
                },
                move || {
                    input_clear_button(move || local("Clear all", "全部清除").to_owned(), clear)
                },
            ))
            .child(field.indicator());
        frame()
            .element_ref(&anchor)
            .on_layout(move |bounds: &nsh_core::geometry::Bounds<Points>| {
                anchor_width.set(bounds.size.width)
            })
            .child(token_track)
            .child(end_lane)
            .child(super::typeahead_menu::menu_surface(
                props.menu,
                dialog,
                list.state,
                search.query,
                anchor,
                None,
                Prop::bind(move || anchor_width.get()),
                props.menu_width,
                dialog_ref,
                opener,
                move || search.input,
                cx.__host(),
                move || {
                    list.content(
                        props.label,
                        Prop::new(None),
                        props.size,
                        props.render_item,
                        props.empty_search_text,
                        cx.__host(),
                        choose,
                    )
                },
                close,
                move || open.get(),
            ))
    };
    let size_prop = props.size;
    let content = view()
        .element_ref(&wrapper)
        .min_w(px(0.))
        .style_when(move || in_group, |s| s.flex_1())
        .on_layout(move |b: &nsh_core::geometry::Bounds<Points>| {
            width.set(b.size.width);
            if !layer_open.get_untracked() {
                height.set(b.size.height);
            }
        })
        .child(dynamic(move || {
            if sheet_mode.get() {
                sheet::control(
                    props.clone(),
                    cx,
                    placeholder,
                    sheet_open,
                    search.query,
                    query,
                    restore_sheet_focus,
                    token,
                )
            } else if layer_mode() && layer_open.get() {
                view()
                    .h(move || height.get())
                    .child(
                        nsh_core::element::overlay()
                            .anchor(&wrapper)
                            .align(Align::Start)
                            .offset(move || -height.get())
                            .on_press_outside(move |_: &nsh_core::geometry::Point<Points>| {
                                layer_open.set(false)
                            })
                            .child(super::table::layer_content({
                                let control = control.clone();
                                move || {
                                    view()
                                        .element_ref(&editor)
                                        .w(move || width.get())
                                        .child(control())
                                }
                            })),
                    )
                    .into_element()
            } else if layer_mode() {
                interaction::guarded_press(
                    interaction::apply_disabled_contract(
                        frame()
                            .element_ref(&placeholder)
                            .role(AccessibilityRole::Group)
                            .label(move || field.name())
                            .optional_accessibility_description(move || {
                                field.description(props.disabled_message.get(), is_read_only())
                            })
                            .focus_visible(|s| {
                                interaction::focus_ring_style(s, FocusRingTone::Accent)
                            })
                            .on_focus(open_layer)
                            .child(when(
                                move || props.start_icon.get().is_some(),
                                move || {
                                    secondary_icon_slot()
                                        .content(props.start_icon)
                                        .host(cx.__host())
                                        .key_name("startIcon")
                                },
                            ))
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .style_with(move |s| inline_row(s, effective_rtl()))
                                    .items_center()
                                    .gap(px(4.))
                                    .child(dynamic(render_tokens)),
                            ),
                        move || props.is_disabled.get(),
                        DisabledTabStop::Focusable,
                    ),
                    move || props.is_disabled.get(),
                    move |_| open_layer(),
                )
                .into_element()
            } else {
                control().into_element()
            }
        }));
    let effective_size = computed(move || size_prop.get());
    if in_group {
        content.into_element()
    } else {
        field
            .wrap_sized(
                content,
                move || {
                    if sheet_mode.get_untracked() || (layer_mode() && !layer_open.get_untracked()) {
                        placeholder.focus()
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
}
