use super::{Highlight, SearchSource, SearchableItem, Suggestions, local};
use crate::components::search_groups::GroupOrder;
use crate::components::search_source::SearchConsumer;
use nsh_core::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum EmptyState {
    Bootstrap,
    Pending,
    NoResults,
}

pub(super) struct PaletteResults {
    pub search: Suggestions,
    pub results: Memo<Vec<SearchableItem>>,
    pub rows: Memo<Vec<SearchableItem>>,
    pub empty_state: Memo<EmptyState>,
    pub empty_node: ElementRef,
    pub message: Signal<String>,
    pub closed_clear: Signal<bool>,
    pub committed: Signal<(SharedString, Vec<SearchableItem>)>,
}

impl PaletteResults {
    pub fn new(
        source: Prop<SearchSource>,
        external_source_lifetime: Prop<bool>,
        query: Signal<SharedString>,
        open: Memo<bool>,
        highlighted: Signal<Option<Highlight>>,
        preselected: impl Fn() -> Option<Highlight> + Copy + 'static,
    ) -> Self {
        let committed = signal((SharedString::default(), Vec::<SearchableItem>::new()));
        let closed_clear = signal(false);
        let search_open = computed(move || open.get() && !closed_clear.get());
        let previous_source = stored(source.get_untracked());
        effect(move || {
            let current_source = source.get();
            if previous_source.replace(current_source.clone()) != current_source {
                closed_clear.set(false);
            }
        });
        effect(move || {
            let _ = query.get();
            let _ = source.get();
            highlighted.set(None);
            if !open.get() {
                closed_clear.set(false);
                committed.set(Default::default());
                query.set(SharedString::default());
            }
        });
        let search = Suggestions::observe(
            source,
            query,
            search_open,
            Prop::new(0),
            Prop::new(u32::MAX),
            GroupOrder::Source,
            SearchConsumer::Palette,
            external_source_lifetime,
            move |term, items| {
                if closed_clear.get_untracked() {
                    return;
                }
                if term.is_empty() {
                    highlighted
                        .set(preselected().filter(|h| items.iter().any(|row| row.id == h.id)));
                }
                committed.set((term.clone(), items.to_vec()));
            },
        );
        let results = computed(move || {
            if closed_clear.get() {
                return Vec::new();
            }
            if search.settled() {
                committed.with(|(_, items)| items.clone())
            } else if search.rows.with(|items| !items.is_empty()) {
                // A source can publish an intermediate batch before its final reply.
                search.rows.get()
            } else {
                let needle = query.with(|text| text.trim().to_lowercase());
                committed.with(|(_, items)| {
                    items
                        .iter()
                        .filter(|row| {
                            needle.is_empty() || row.label.to_lowercase().contains(&needle)
                        })
                        .cloned()
                        .collect()
                })
            }
        });
        let rows = computed(move || {
            let mut rows = results.get();
            GroupOrder::UngroupedLast.arrange(&mut rows);
            rows
        });
        let empty_state = computed(move || {
            if closed_clear.get() || query.with(|term| term.is_empty()) {
                EmptyState::Bootstrap
            } else if committed.with(|(term, _)| !term.is_empty()) {
                EmptyState::NoResults
            } else {
                EmptyState::Pending
            }
        });
        let empty_node = element_ref();
        let message = signal(String::new());
        effect(move || {
            message.set(String::new());
            if !search_open.get() {
                return;
            }
            if search.loading() {
                // Instant sources settle before the next frame. Superseding the request
                // disposes this effect's task before it can publish an old busy notice.
                spawn(async move {
                    next_frame().await;
                    if search.loading() {
                        message.set(local("Loading", "加载中").to_owned());
                    }
                });
            } else if search.settled() {
                let (bootstrap, count) =
                    committed.with(|(term, items)| (term.is_empty(), items.len()));
                if bootstrap {
                    return;
                }
                if count == 0 {
                    after_answer(move || {
                        let words = empty_node.text_content();
                        spawn(async move {
                            let words = words.await;
                            if search.settled()
                                && rows.with(Vec::is_empty)
                                && search_open.get_untracked()
                            {
                                message.set(words);
                            }
                        });
                    });
                } else {
                    let suffix = if count == 1 {
                        local(" result", " 个结果")
                    } else {
                        local(" results", " 个结果")
                    };
                    message.set(format!("{count}{suffix}"));
                }
            }
        });
        Self {
            results,
            search,
            rows,
            empty_state,
            empty_node,
            message,
            closed_clear,
            committed,
        }
    }
}
