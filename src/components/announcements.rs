use nsh_core::prelude::*;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

pub(super) struct Utterance {
    pub(super) words: String,
    /// A loading notice expires if its source settles before the live region is updated.
    pub(super) pending: Option<Rc<Cell<bool>>>,
}

#[derive(Clone, Copy)]
pub(super) struct Announcements {
    id: u64,
    text: Signal<String>,
    owner: Owner,
    modal: bool,
}

impl PartialEq for Announcements {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

struct PageQueue {
    messages: Vec<Utterance>,
    scheduled: bool,
}

thread_local! {
    static NEXT_CHANNEL_ID: Cell<u64> = const { Cell::new(1) };
    static CHANNEL_QUEUES: RefCell<HashMap<u64, Vec<Utterance>>> = RefCell::new(HashMap::new());
    static PRESENTED_MODALS: RefCell<Vec<Announcements>> = const { RefCell::new(Vec::new()) };
    static PAGE_QUEUE: RefCell<PageQueue> = const {
        RefCell::new(PageQueue {
            messages: Vec::new(),
            scheduled: false,
        })
    };
}

struct PageFlushGuard {
    armed: bool,
}

impl Drop for PageFlushGuard {
    fn drop(&mut self) {
        if self.armed {
            PAGE_QUEUE.with(|cell| {
                let mut state = cell.borrow_mut();
                state.messages.clear();
                state.scheduled = false;
            });
        }
    }
}

fn next_channel_id() -> u64 {
    NEXT_CHANNEL_ID.with(|cell| {
        let id = cell.get();
        cell.set(id.wrapping_add(1).max(1));
        id
    })
}

fn note_presented(channel: Announcements) {
    PRESENTED_MODALS.with(|stack| {
        let mut stack = stack.borrow_mut();
        stack.retain(|item| *item != channel && item.is_live());
        stack.push(channel);
    });
}

fn forget_presented(channel: Announcements) {
    PRESENTED_MODALS.with(|stack| {
        let mut stack = stack.borrow_mut();
        stack.retain(|item| *item != channel && item.is_live());
    });
}

fn is_presented(channel: Announcements) -> bool {
    PRESENTED_MODALS.with(|stack| stack.borrow().iter().any(|item| *item == channel))
}

fn top_exposed_modal() -> Option<Announcements> {
    PRESENTED_MODALS.with(|stack| {
        let mut stack = stack.borrow_mut();
        stack.retain(|item| item.is_live());
        stack.last().copied()
    })
}

fn collect_unique(messages: Vec<Utterance>) -> Vec<String> {
    let mut words = Vec::new();
    for message in messages {
        if !message.words.is_empty()
            && message.pending.as_ref().is_none_or(|p| p.get())
            && !words.contains(&message.words)
        {
            words.push(message.words);
        }
    }
    words
}

fn enqueue_page(message: Utterance) {
    if message.words.is_empty() {
        return;
    }
    let start = PAGE_QUEUE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.messages.push(message);
        if state.scheduled {
            false
        } else {
            state.scheduled = true;
            true
        }
    });
    if start {
        Owner::detached().run(|| {
            spawn(async move {
                let mut guard = PageFlushGuard { armed: true };
                next_frame().await;
                let drained = PAGE_QUEUE.with(|cell| {
                    let mut state = cell.borrow_mut();
                    state.scheduled = false;
                    std::mem::take(&mut state.messages)
                });
                guard.armed = false;
                let words = collect_unique(drained);
                if !words.is_empty() {
                    announce_for_accessibility(words.join(" "));
                }
            });
        });
    }
}

fn forward_beyond(from: Announcements, waiting: Vec<Utterance>) {
    if waiting.is_empty() {
        return;
    }
    let target = top_exposed_modal().filter(|top| *top != from);
    for message in waiting {
        if message.pending.as_ref().is_some_and(|p| !p.get()) {
            continue;
        }
        match target {
            Some(modal) => modal.enqueue(message),
            None => enqueue_page(message),
        }
    }
}

impl Announcements {
    pub(super) fn new() -> Self {
        Self::with_modal(false)
    }

    fn with_modal(modal: bool) -> Self {
        let id = next_channel_id();
        let text = signal(String::new());
        cleanup(move || {
            CHANNEL_QUEUES.with(|queues| {
                queues.borrow_mut().remove(&id);
            });
        });
        effect(move || {
            if !text.with(String::is_empty) {
                let timer = nsh_core::element::set_timeout(Duration::from_secs(2), move || {
                    text.set(String::new());
                });
                cleanup(move || timer.cancel());
            }
        });
        Self {
            id,
            text,
            owner: Owner::current(),
            modal,
        }
    }

    fn is_live(self) -> bool {
        untracked(|| self.text.try_get().is_some())
    }

    fn take_unexposed(self) -> Vec<Utterance> {
        CHANNEL_QUEUES.with(|queues| queues.borrow_mut().remove(&self.id).unwrap_or_default())
    }

    /// Projected JSX children inherit their rendering component's context.
    pub(super) fn provide_modal(active: impl Fn() -> bool + 'static) -> Self {
        let channel = Self::with_modal(true);
        let parent = use_context::<Prop<Option<Self>>>();
        let active = computed(active);
        provide_context(Prop::bind(move || {
            if active.get() {
                Some(channel)
            } else {
                parent.and_then(|scope| scope.get())
            }
        }));
        effect(move || {
            if active.get() {
                note_presented(channel);
                cleanup(move || {
                    forget_presented(channel);
                    let waiting = channel.take_unexposed();
                    if channel.is_live() {
                        channel.text.set(String::new());
                    }
                    forward_beyond(channel, waiting);
                });
            }
        });
        channel
    }

    pub(super) fn region(self) -> impl IntoElement {
        crate::visually_hidden(move || self.text.get())
            .role(AccessibilityRole::Summary)
            .accessibility_live_region(nsh_core::LiveRegion::Polite)
    }

    pub(super) fn clear(self) {
        CHANNEL_QUEUES.with(|queues| {
            queues.borrow_mut().remove(&self.id);
        });
        if self.is_live() {
            self.text.set(String::new());
        }
    }

    pub(super) fn say(self, words: String) {
        self.enqueue(Utterance {
            words,
            pending: None,
        });
    }

    fn say_routed(self, message: Utterance) {
        if message.words.is_empty() {
            return;
        }
        if !self.modal {
            self.enqueue(message);
            return;
        }
        if !is_presented(self) {
            forward_beyond(self, vec![message]);
            return;
        }
        if top_exposed_modal().is_some_and(|top| top != self) {
            // Covered by a later modal: clear this region and suppress announcements
            // until this modal is exposed on top again.
            self.clear();
            return;
        }
        self.enqueue(message);
    }

    pub(super) fn enqueue(self, message: Utterance) {
        if message.words.is_empty() || !self.is_live() {
            return;
        }
        let first = CHANNEL_QUEUES.with(|queues| {
            let mut map = queues.borrow_mut();
            let entry = map.entry(self.id).or_default();
            entry.push(message);
            entry.len() == 1
        });
        if first {
            self.text.set(String::new());
            self.owner.run(|| {
                spawn(async move {
                    next_frame().await;
                    let drained = self.take_unexposed();
                    if drained.is_empty() {
                        return;
                    }
                    if self.modal {
                        if !is_presented(self) {
                            forward_beyond(self, drained);
                            return;
                        }
                        if top_exposed_modal().is_some_and(|top| top != self) {
                            if self.is_live() {
                                self.text.set(String::new());
                            }
                            return;
                        }
                    }
                    let words = collect_unique(drained);
                    if !words.is_empty() && self.is_live() {
                        self.text.set(words.join(" "));
                    }
                })
            });
        }
    }
}

/// Capture the presenting modal during render, while its context is available.
pub(super) fn polite() -> impl Fn(String) + Copy {
    let scope = use_context::<Prop<Option<Announcements>>>();
    move |words| match scope.and_then(|scope| scope.get_untracked()) {
        Some(channel) => channel.say_routed(Utterance {
            words,
            pending: None,
        }),
        None => enqueue_page(Utterance {
            words,
            pending: None,
        }),
    }
}
