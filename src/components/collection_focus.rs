//! One keyboard stop shared by mounted collection items, in their actual layout order.
use nsh_core::{
    RevealOptions, ScrollAlignment,
    element::{KeyOptions, OrderWatch, watch_order},
    keymap::When,
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy)]
pub(super) struct Stop {
    pub node: ElementRef,
    pub selected: Memo<bool>,
    pub disabled: Memo<bool>,
}

#[derive(Clone)]
pub(super) struct CollectionFocus {
    items: Rc<RefCell<Vec<Stop>>>,
    order: OrderWatch,
    changed: Signal<u64>,
    last: Signal<Option<ElementRef>>,
    pub focused: Signal<Option<ElementRef>>,
    stop: Memo<Option<ElementRef>>,
}

impl CollectionFocus {
    pub fn new() -> Self {
        let items = Rc::new(RefCell::new(Vec::<Stop>::new()));
        let changed = signal(0);
        let last = signal(None);
        let focused = signal(None);
        let (read, write) = (items.clone(), items.clone());
        let order = watch_order(
            move || read.borrow().iter().map(|s| s.node).collect(),
            move |order| {
                let previous = write.borrow().clone();
                *write.borrow_mut() = order
                    .iter()
                    .filter_map(|i| previous.get(*i).copied())
                    .collect();
                changed.update(|n| *n += 1);
            },
        );
        let read = items.clone();
        let stop = computed(move || {
            changed.get();
            let all = read.borrow();
            let mut enabled = all.iter().filter(|s| !s.disabled.get());
            let previous = last.get();
            enabled
                .clone()
                .find(|s| Some(s.node) == previous)
                .or_else(|| enabled.clone().find(|s| s.selected.get()))
                .or_else(|| enabled.next())
                .map(|s| s.node)
        });
        Self {
            items,
            order,
            changed,
            last,
            focused,
            stop,
        }
    }
    pub fn register(&self, selected: Memo<bool>, disabled: Memo<bool>) -> ElementRef {
        let node = element_ref();
        self.items.borrow_mut().push(Stop {
            node,
            selected,
            disabled,
        });
        self.changed.update(|n| *n += 1);
        self.order.invalidate();
        let group = self.clone();
        cleanup(move || {
            group.items.borrow_mut().retain(|s| s.node != node);
            if group.focused.try_get() == Some(Some(node)) {
                group.focused.try_set(None);
            }
            if let Some(n) = group.changed.try_get() {
                group.changed.try_set(n + 1);
                group.order.invalidate();
            }
        });
        node
    }
    pub fn row(&self, node: ElementRef) -> View {
        let (last, focused, stop) = (self.last, self.focused, self.stop);
        view()
            .element_ref(&node)
            .focusable(move || stop.get() == Some(node))
            .on_focus(move || {
                last.set(Some(node));
                focused.set(Some(node));
            })
            .on_blur(move || {
                if focused.try_get() == Some(Some(node)) {
                    focused.try_set(None);
                }
            })
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(-2.))
                    .outline_color(crate::theme::focus)
            })
    }
    pub fn tab_stop(&self) -> Memo<Option<ElementRef>> {
        self.stop
    }

    pub fn take(&self, node: ElementRef) {
        self.last.set(Some(node));
    }
    pub fn go(&self, node: ElementRef) {
        self.take(node);
        node.focus();
        reveal(node);
    }
    pub fn reveal_selected(&self) {
        if let Some(s) = self
            .items
            .borrow()
            .iter()
            .find(|s| s.selected.get_untracked())
        {
            reveal(s.node);
        }
    }
    pub fn enabled(&self) -> Vec<ElementRef> {
        self.items
            .borrow()
            .iter()
            .filter(|s| !s.disabled.get_untracked())
            .map(|s| s.node)
            .collect()
    }
    pub fn step(&self, key: &str, wrap: bool) {
        let rows = self.enabled();
        let Some(at) = rows
            .iter()
            .position(|s| Some(*s) == self.focused.get_untracked())
        else {
            return;
        };
        let len = rows.len();
        let next = match key {
            "home" => 0,
            "end" => len - 1,
            "previous" if wrap => (at + len - 1) % len,
            "previous" => at.saturating_sub(1),
            _ if wrap => (at + 1) % len,
            _ => (at + 1).min(len - 1),
        };
        self.go(rows[next]);
    }
}
pub(super) fn reveal(node: ElementRef) {
    node.reveal(
        RevealOptions::default()
            .vertical(ScrollAlignment::Nearest)
            .animated(!reduce_motion()),
    );
}
pub(super) fn bind(key: &str, action: impl Fn() + 'static) {
    on_key_with(
        key,
        KeyOptions {
            when: When::NotEditing,
            repeat: true,
            for_focus: true,
            ..Default::default()
        },
        move |_| action(),
    );
}
