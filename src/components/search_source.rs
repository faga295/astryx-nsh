pub(crate) mod static_source;

use super::node_content::{RetainedJsValue, retain_js_value};
use super::search_groups::GroupOrder;
use crate::{CallbackProp, ChatToolCallData, NodeContent};
use nsh_core::{
    element::{Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

/// A suggestion, including the source's original JS object when supplied from TSX.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchableItem {
    pub id: SharedString,
    pub label: SharedString,
    pub action: Option<NodeContent>,
    pub element: Option<NodeContent>,
    /// Group heading provided by auxiliaryData.group.
    pub group: Option<SharedString>,
    /// The optional entity photo supplied in auxiliaryData.photo.
    pub photo: Option<SharedString>,
    pub auxiliary_data: Option<ChatToolCallData>,
    #[doc(hidden)]
    pub original: Option<RetainedJsValue>,
}
impl JsValue for SearchableItem {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("SearchableItem", |_| "export interface SearchableItem<TAuxData = unknown> { id: string; label: string; action?: JSX.Element; element?: JSX.Element; auxiliaryData?: TAuxData; }".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        fn read<T: JsValue>(v: JsIn<'_>, key: &str) -> Result<T, PropError> {
            T::from_js(v.field(key)?.get())
        }
        let aux = v.field("auxiliaryData")?;
        let auxiliary_string = |key| -> Result<Option<SharedString>, PropError> {
            if aux.get().kind() == nsh_core::element::JsKind::Object {
                Ok(aux.get().field(key)?.get().as_string().map(Into::into))
            } else {
                Ok(None)
            }
        };
        Ok(Self {
            group: auxiliary_string("group")?,
            photo: auxiliary_string("photo")?,
            id: read(v, "id")?,
            label: read(v, "label")?,
            action: read(v, "action")?,
            element: read(v, "element")?,
            auxiliary_data: read(v, "auxiliaryData")?,
            original: Some(retain_js_value(v)?),
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(original) = &self.original {
            return original.to_js(h);
        }
        let obj = JsOwned::new(h, h.new_object()?);
        for (name, value) in [
            ("id", JsValue::to_js(&self.id, h)?),
            ("label", JsValue::to_js(&self.label, h)?),
            ("action", JsValue::to_js(&self.action, h)?),
            ("element", JsValue::to_js(&self.element, h)?),
            ("auxiliaryData", JsValue::to_js(&self.auxiliary_data, h)?),
        ] {
            h.set_field(obj.get().raw(), name, value.into_raw())?;
        }
        Ok(obj)
    }
}

#[class(interface)]
pub struct SearchContext {
    pub apply: Box<dyn Fn(Vec<SearchableItem>)>,
}
#[class]
impl SearchContext {
    /// Deliver intermediate results while an asynchronous search is pending.
    pub fn update(&self, items: Vec<SearchableItem>) {
        (self.apply)(items);
    }
}
#[derive(Clone)]
pub struct SearchUpdates(Instance<SearchContext>);
impl SearchUpdates {
    pub fn new(apply: impl Fn(Vec<SearchableItem>) + 'static) -> Self {
        Self(Instance::new(SearchContext {
            apply: Box::new(apply),
        }))
    }
    pub fn update(&self, items: Vec<SearchableItem>) {
        self.0.with(|c| c.update(items));
    }
}
impl JsValue for SearchUpdates {
    fn ts_type(t: &mut TsTypes) -> String {
        t.class(SearchContext::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<SearchContext> as Arg>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(h)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct SearchSource {
    pub search: CallbackProp<(SharedString, SearchUpdates), Vec<SearchableItem>>,
    pub bootstrap: CallbackProp<(), Vec<SearchableItem>>,
    pub cancel: Option<CallbackProp>,
}
impl Default for SearchSource {
    fn default() -> Self {
        Self {
            search: CallbackProp::sync(|_| vec![]),
            bootstrap: CallbackProp::sync(|_| vec![]),
            cancel: None,
        }
    }
}
impl JsValue for SearchSource {
    fn ts_type(t: &mut TsTypes) -> String {
        <SearchableItem as JsValue>::ts_type(t);
        t.declare("SearchSource", |_|"export interface SearchSource<T extends SearchableItem = SearchableItem> { search(query: string, context?: {update(items: T[]): void}): T[] | Promise<T[]>; bootstrap(): T[] | Promise<T[]>; cancel?(): void; }".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let source = retain_js_value(v)?;
        let bind = |key| {
            let method = v.field(key)?;
            super::js_method::invoke(method.get(), "bind", vec![source.to_js(v.host())?])
        };
        Ok(Self {
            search: JsValue::from_js(bind("search")?.get())?,
            bootstrap: JsValue::from_js(bind("bootstrap")?.get())?,
            cancel: if v.field("cancel")?.get().is_nullish() {
                None
            } else {
                Some(JsValue::from_js(bind("cancel")?.get())?)
            },
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        for (name, value) in [
            ("search", JsValue::to_js(&self.search, h)?),
            ("bootstrap", JsValue::to_js(&self.bootstrap, h)?),
            ("cancel", JsValue::to_js(&self.cancel, h)?),
        ] {
            h.set_field(obj.get().raw(), name, value.into_raw())?;
        }
        Ok(obj)
    }
}

/// Invalidate intermediate updates and final replies together when a query changes.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum SearchPhase {
    Idle,
    Deriving,
    Debouncing,
    Loading,
    Cancelled,
    Settled,
    Failed,
}

/// Additional choices computed from the query and its capped, source-ordered matches.
pub type QueryEntries =
    crate::SyncCallbackProp<(SharedString, Vec<SearchableItem>), Vec<SearchableItem>>;

#[derive(Clone, Copy)]
pub(super) struct QueryEntrySource {
    pub callback: Prop<Option<QueryEntries>>,
    pub local_only: Memo<bool>,
}

#[derive(Clone, Copy)]
pub(super) enum SearchConsumer {
    Combobox {
        entries: Option<QueryEntrySource>,
        eligible: Memo<bool>,
    },
    Tokenizer {
        selected_ids: Memo<Vec<SharedString>>,
        refresh: Signal<u64>,
        published: Signal<u64>,
        eligible: Memo<bool>,
        full: Memo<bool>,
    },
    Sheet {
        eligible: Memo<bool>,
    },
    Palette,
}

#[derive(Clone, PartialEq)]
struct SearchInput {
    query: SharedString,
    limit: u32,
    delay: u32,
    revision: u64,
    committed_refresh: u64,
}

#[derive(Clone, PartialEq)]
struct SearchRead {
    source: SearchSource,
    input: SearchInput,
    keep_display: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Suggestions {
    pub rows: Signal<Vec<SearchableItem>>,
    pub active: Signal<usize>,
    pub trailing_entries: Signal<usize>,
    pub(super) phase: Signal<SearchPhase>,
    pub(super) requested: Memo<bool>,
    pub(super) unread_source: Stored<bool>,
    pub(super) result_count: Signal<Option<usize>>,
    pub(super) revision: Stored<u64>,
    pub(super) epoch: Signal<u64>,
}

fn notify_cancel(callback: Option<CallbackProp>) {
    if let Some(cancel) = callback {
        let job = untracked(|| cancel.call(()));
        spawn(async move {
            let _ = job.await;
        });
    }
}

impl SearchSource {
    pub(super) fn cancel(&self) {
        notify_cancel(self.cancel.clone());
    }

    pub(super) fn cancel_after_event(&self) {
        let cancel = self.cancel.clone();
        after_answer(move || notify_cancel(cancel));
    }
}

impl Suggestions {
    pub fn observe(
        source: Prop<SearchSource>,
        query: Signal<SharedString>,
        open: Memo<bool>,
        delay: Prop<u32>,
        limit: Prop<u32>,
        order: GroupOrder,
        consumer: SearchConsumer,
        external_source_lifetime: Prop<bool>,
        on_untrimmed_final: impl Fn(&SharedString, &[SearchableItem]) + Copy + 'static,
    ) -> Self {
        let palette = matches!(consumer, SearchConsumer::Palette);
        let is_sheet = matches!(consumer, SearchConsumer::Sheet { .. });
        let entries = match consumer {
            SearchConsumer::Combobox { entries, .. } => entries,
            SearchConsumer::Tokenizer { .. }
            | SearchConsumer::Sheet { .. }
            | SearchConsumer::Palette => None,
        };
        let sheet_cancel = std::rc::Rc::new(std::cell::RefCell::new(None::<CallbackProp>));
        if is_sheet {
            let active_cancel = sheet_cancel.clone();
            cleanup(move || {
                notify_cancel(active_cancel.borrow_mut().take());
            });
        } else if !external_source_lifetime.get_untracked() {
            effect(move || {
                if let SearchConsumer::Tokenizer {
                    selected_ids, full, ..
                } = consumer
                {
                    if full.get() {
                        return;
                    }
                    selected_ids.with(|_| ());
                }
                if !palette || open.get() {
                    let cancel = source.get().cancel;
                    cleanup(move || notify_cancel(cancel));
                }
            });
        }
        let state = Self {
            rows: signal(vec![]),
            active: signal(0),
            trailing_entries: signal(0),
            phase: signal(SearchPhase::Idle),
            requested: open,
            unread_source: stored(false),
            result_count: signal(None),
            revision: stored(0),
            epoch: signal(0u64),
        };
        let epoch = state.epoch;
        let last = stored(None::<SearchRead>);
        let started_refresh = stored(0);
        let observed_source = stored(source.get_untracked());
        let was_open = stored(false);
        let dismissed = stored(None::<u64>);
        let dropped_debounce = stored(None::<SearchRead>);
        let request = computed(move || {
            let source = source.get();
            if observed_source.replace(source.clone()) != source {
                state.unread_source.replace(true);
            }
            let wanted = open.get();
            let previously_open = was_open.replace(wanted);
            let eligible = match consumer {
                SearchConsumer::Combobox { eligible, .. }
                | SearchConsumer::Tokenizer { eligible, .. } => eligible.get(),
                SearchConsumer::Sheet { eligible } => wanted && eligible.get(),
                SearchConsumer::Palette => wanted,
            };
            if !eligible {
                last.replace(None);
                dropped_debounce.replace(None);
                return None;
            }
            let input = SearchInput {
                query: query.get(),
                limit: limit.get(),
                delay: delay.get(),
                revision: state.revision.get(),
                committed_refresh: match consumer {
                    SearchConsumer::Tokenizer { refresh, .. } => refresh.get(),
                    _ => 0,
                },
            };
            let phase = state.phase.get_untracked();
            // Pinned upstream BaseTypeahead clears its debounce timeout on dismissal
            // or query change, not on a source-only replacement, so the scheduled
            // search still runs against the source that scheduled it.
            if !palette
                && !is_sheet
                && wanted
                && previously_open
                && phase == SearchPhase::Debouncing
                && let Some(debouncing) = last.with(|previous| {
                    previous
                        .as_ref()
                        .filter(|read| !read.keep_display && read.input == input)
                        .cloned()
                })
            {
                return Some(debouncing);
            }
            let keep_display = !palette
                && !is_sheet
                && wanted
                && previously_open
                && input.committed_refresh == started_refresh.get()
                && phase != SearchPhase::Debouncing
                && last.with(|previous| {
                    previous.as_ref().is_some_and(|read| {
                        read.input == input && (read.keep_display || read.source != source)
                    })
                });
            let key = SearchRead {
                source,
                input,
                keep_display,
            };
            if !wanted {
                let current = last.with(|last| last.as_ref() == Some(&key));
                let debouncing_same_input = phase == SearchPhase::Debouncing
                    && last.with(|last| {
                        last.as_ref()
                            .is_some_and(|read| !read.keep_display && read.input == key.input)
                    });
                if previously_open && (current || debouncing_same_input) {
                    dismissed.replace(Some(epoch.get_untracked()));
                    if phase == SearchPhase::Debouncing {
                        dropped_debounce.replace(Some(key.clone()));
                    }
                }
                // A running typed request can still publish batches or settle after
                // dismissal. Keep its worker alive without reopening the popup.
                if current
                    && (phase == SearchPhase::Loading
                        || state.rows.with_untracked(|rows| !rows.is_empty()))
                {
                    return Some(key);
                }
                last.replace(None);
                return None;
            }
            let mut key = key;
            if !previously_open
                && last.with(|last| last.as_ref() == Some(&key))
                && state.rows.with_untracked(Vec::is_empty)
                && (matches!(phase, SearchPhase::Failed | SearchPhase::Cancelled)
                    || (key.input.query.is_empty() && phase == SearchPhase::Settled))
            {
                // Cancellation rejected the hidden request, or bootstrap produced no choices.
                key.input.revision = state.revision.with(|revision| {
                    *revision = revision.wrapping_add(1);
                    *revision
                });
            }
            last.replace(Some(key.clone()));
            Some(key)
        });
        effect(move || {
            let read = request.get();
            if is_sheet {
                notify_cancel(sheet_cancel.borrow_mut().take());
            }
            let refreshing = read
                .as_ref()
                .is_some_and(|read| started_refresh.get() != read.input.committed_refresh);
            let ticket = epoch.get_untracked().wrapping_add(1);
            epoch.set(ticket);
            if read.as_ref().is_some_and(|read| read.keep_display) {
                // Replacing a source invalidates its replies, but isn't a new search.
                // The displayed snapshot stays navigable until a new read is requested.
                state.result_count.set(None);
                if state.phase.get_untracked() == SearchPhase::Loading {
                    state
                        .phase
                        .set(if state.rows.with_untracked(Vec::is_empty) {
                            SearchPhase::Cancelled
                        } else {
                            SearchPhase::Idle
                        });
                }
                return;
            }
            let retains_previous_rows = refreshing || (is_sheet && read.is_some());
            if !retains_previous_rows {
                state.active.set(0);
                state.rows.set(vec![]);
            }
            state.trailing_entries.set(0);
            state.result_count.set(None);
            state.phase.set(SearchPhase::Idle);
            let Some(read) = read else {
                if let Some(entries) = entries
                    && entries.local_only.get()
                    && let Some(callback) = entries.callback.get()
                {
                    let text = query.get();
                    state.phase.set(SearchPhase::Deriving);
                    after_answer(move || {
                        if epoch.try_get() == Some(ticket) {
                            let result = callback.call((text, vec![]));
                            spawn(async move {
                                let rows = result.await.unwrap_or_default();
                                if epoch.try_get() == Some(ticket) {
                                    batch(|| {
                                        state.trailing_entries.set(rows.len());
                                        state.replace_rows(rows);
                                        state.phase.set(SearchPhase::Idle);
                                    });
                                }
                            });
                        }
                    });
                }
                return;
            };
            state.unread_source.replace(false);
            let immediate = dropped_debounce.replace(None).as_ref() == Some(&read);
            let src = read.source;
            let query = read.input.query;
            // A streamed reply settles with the handler that started this query.
            let derive = entries.and_then(|entries| entries.callback.get_untracked());
            let count = read.input.limit as usize;
            let delay = read.input.delay;
            let bootstrap = if is_sheet {
                query.trim().is_empty()
            } else {
                query.is_empty()
            };
            let debounce = !refreshing && !immediate && !bootstrap && delay > 0;
            state.phase.set(if debounce {
                SearchPhase::Debouncing
            } else {
                SearchPhase::Loading
            });
            let sheet_cancel_run = sheet_cancel.clone();
            let run = async move {
                if debounce {
                    nsh_core::element::timer(std::time::Duration::from_millis(u64::from(delay)))
                        .await;
                }
                if epoch.try_get() != Some(ticket) {
                    return;
                }
                started_refresh.replace(read.input.committed_refresh);
                state.phase.set(SearchPhase::Loading);
                // JavaScript may call update outside the reactive engine frame. Queue it
                // together with the final result so both are applied in source order.
                let (send, mut receive) =
                    tokio::sync::mpsc::unbounded_channel::<(Option<Vec<SearchableItem>>, bool)>();
                let requested = query.clone();
                spawn(async move {
                    // Retain capped source order for deriving entries if a streamed search fails.
                    let mut partial = None;
                    let mut match_count = 0;
                    let mut published_batch = false;
                    while let Some((mut items, complete)) = receive.recv().await {
                        if epoch.try_get() != Some(ticket) {
                            break;
                        }
                        let failed = items.is_none();
                        let untrimmed_final = complete.then(|| items.clone().unwrap_or_default());
                        if let Some(items) = &mut items {
                            if let SearchConsumer::Tokenizer { selected_ids, .. } = consumer {
                                selected_ids.with_untracked(|ids| {
                                    items.retain(|item| !ids.contains(&item.id))
                                });
                                if !complete && items.is_empty() {
                                    continue;
                                }
                            }
                            published_batch = true;
                            match_count = items.len();
                        } else if retains_previous_rows && !published_batch {
                            state.replace_rows(vec![]);
                        }
                        if let Some(mut items) = items.or_else(|| partial.take()) {
                            items.truncate(count);
                            let mut trailing = Vec::new();
                            if let Some(callback) = &derive
                                && !requested.is_empty()
                            {
                                if complete {
                                    trailing = callback
                                        .call((requested.clone(), items.clone()))
                                        .await
                                        .unwrap_or_default();
                                    if epoch.try_get() != Some(ticket) {
                                        break;
                                    }
                                } else if !items.is_empty() {
                                    partial = Some(items.clone());
                                }
                            }
                            match_count += trailing.len();
                            order.arrange(&mut items);
                            state.trailing_entries.set(trailing.len());
                            items.extend(trailing);
                            batch(|| {
                                state.replace_rows(items);
                                if let SearchConsumer::Tokenizer { published, .. } = consumer {
                                    published.set(ticket);
                                }
                            });
                        }
                        if complete {
                            let cancelled = failed && dismissed.get() == Some(ticket);
                            let phase = if cancelled && state.rows.with_untracked(Vec::is_empty) {
                                SearchPhase::Cancelled
                            } else if failed {
                                SearchPhase::Failed
                            } else {
                                SearchPhase::Settled
                            };
                            state.phase.set(phase);
                            if let Some(untrimmed_final) = &untrimmed_final {
                                on_untrimmed_final(&requested, untrimmed_final);
                            }
                            if !palette
                                && !is_sheet
                                && !requested.is_empty()
                                && !cancelled
                                && (!failed || state.rows.with_untracked(|rows| !rows.is_empty()))
                            {
                                state.result_count.set(Some(match_count));
                            }
                            break;
                        }
                    }
                });
                let updates = send.clone();
                if is_sheet {
                    *sheet_cancel_run.borrow_mut() = src.cancel.clone();
                } else if palette || !query.is_empty() {
                    notify_cancel(src.cancel);
                }
                let result = if bootstrap {
                    src.bootstrap.call(()).await
                } else {
                    src.search
                        .call((
                            query,
                            SearchUpdates::new(move |items| {
                                if !items.is_empty() {
                                    let _ = updates.send((Some(items), false));
                                }
                            }),
                        ))
                        .await
                };
                if is_sheet && epoch.try_get() == Some(ticket) {
                    sheet_cancel_run.borrow_mut().take();
                }
                if let Err(error) = &result {
                    eprintln!("SearchSource: {error}");
                }
                let _ = send.send((result.ok(), true));
            };
            if is_sheet {
                spawn(run);
            } else {
                after_answer(move || {
                    spawn(run);
                });
            }
        });
        state
    }
    pub fn announce_results(self, list_open: Memo<bool>, has_create: impl Fn() -> bool + 'static) {
        let announce = super::announcements::polite();
        effect(move || {
            if list_open.get()
                && let Some(matches) = self.result_count.get()
            {
                self.result_count.set(None);
                let count = matches + usize::from(has_create());
                if count > 0 {
                    let noun = super::field::local(
                        if count == 1 { "result" } else { "results" },
                        "个结果",
                    );
                    announce(format!("{count} {noun}"));
                }
            }
        });
    }

    pub fn forget(self) {
        self.result_count.set(None);
        self.revision
            .with(|revision| *revision = revision.wrapping_add(1));
        self.epoch.update(|epoch| *epoch = epoch.wrapping_add(1));
    }

    pub fn loading(self) -> bool {
        self.requested.get() && self.phase.get() == SearchPhase::Loading
    }
    pub fn settled(self) -> bool {
        matches!(self.phase.get(), SearchPhase::Settled | SearchPhase::Failed)
    }
    pub fn is_empty_search(self) -> bool {
        self.settled() && self.rows.with(Vec::is_empty)
    }
    pub fn replace_rows(self, rows: Vec<SearchableItem>) {
        let index = self.active.get_untracked();
        let active = self.rows.with_untracked(|previous| {
            previous
                .get(index)
                .and_then(|item| rows.iter().position(|next| next.id == item.id))
        });
        self.rows.set(rows);
        self.active.set(active.unwrap_or(0));
    }
    pub fn step(self, forward: bool) {
        let len = self.rows.with_untracked(Vec::len);
        if len > 0 {
            self.active.update(|i| {
                *i = if forward {
                    (*i + 1) % len
                } else {
                    (*i + len - 1) % len
                }
            });
        }
    }
}
