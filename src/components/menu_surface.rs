//! Menu interaction and surfaces built from NSH's public primitives.
//! Regions stay outside the menu viewport, so they keep ordinary Tab behavior.
use super::{field::effective_rtl, interaction};
use crate::theme;
use nsh_base::OpenChangeReason;
use nsh_core::{
    RevealOptions, ScrollAlignment,
    element::{KeyOptions, OrderWatch, Style, watch_order},
    keymap::When,
    prelude::*,
    time::{Instant, now},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type Action = Rc<dyn Fn()>;
type Close = Rc<dyn Fn(OpenChangeReason)>;
type Content = Rc<dyn Fn() -> AnyElement>;

#[derive(Clone)]
struct Row {
    id: u64,
    node: ElementRef,
    label: Rc<dyn Fn() -> Option<SharedString>>,
    disabled: Rc<dyn Fn() -> bool>,
    activate: Action,
    submenu: Option<Action>,
}

struct Shared {
    owner: Owner,
    next: Cell<u64>,
    active: Signal<u64>,
    close: Close,
    pointer_drag_open: Cell<bool>,
}
struct Level {
    id: u64,
    panel_id: SharedString,
    open: Memo<bool>,
    parent: Option<MenuSurfaceContext>,
    shared: Rc<Shared>,
    rows: RefCell<Vec<Row>>,
    order: RefCell<Option<OrderWatch>>,
    current: Signal<Option<u64>>,
    focused: Signal<Option<u64>>,
    pending: Cell<Option<bool>>,
    pointer_open: Cell<bool>,
    passive_open: Cell<bool>,
    initialized: Cell<bool>,
    covered: Signal<u32>,
    covering_parent: Cell<bool>,
    typing: RefCell<(String, Option<Instant>)>,
    panel: ElementRef,
    viewport: ElementRef,
    panel_focused: Signal<bool>,
    viewport_focused: Signal<bool>,
    regions: Signal<bool>,
    leave: RefCell<Close>,
    close_child: RefCell<Vec<(u64, Close)>>,
    movement: Cell<u64>,
    focus_pending: Cell<bool>,
    tab_blur: Cell<bool>,
}

/// One menu level. Children inherit its root dismissal and active-level state.
#[derive(Clone)]
pub(crate) struct MenuSurfaceContext(Rc<Level>);

impl MenuSurfaceContext {
    pub(crate) fn panel_id(&self) -> SharedString {
        self.0.panel_id.clone()
    }

    pub(crate) fn new(open: Memo<bool>, close: Close, parent: Option<Self>) -> Self {
        let shared = parent
            .as_ref()
            .map(|p| p.0.shared.clone())
            .unwrap_or_else(|| {
                Rc::new(Shared {
                    owner: Owner::current(),
                    next: Cell::new(1),
                    active: signal(0),
                    close: close.clone(),
                    pointer_drag_open: Cell::new(false),
                })
            });
        let id = shared.next.get();
        shared.next.set(id + 1);
        thread_local! { static NEXT_PANEL: Cell<u64> = const { Cell::new(1) }; }
        let panel_id = NEXT_PANEL.with(|counter| {
            let n = counter.get();
            counter.set(n + 1);
            format!("astryx-menu-{n}").into()
        });
        let context = Self(Rc::new(Level {
            panel_id,
            id,
            open,
            parent,
            shared,
            rows: RefCell::new(Vec::new()),
            order: RefCell::new(None),
            current: signal(None),
            focused: signal(None),
            pending: Cell::new(None),
            pointer_open: Cell::new(false),
            passive_open: Cell::new(false),
            initialized: Cell::new(false),
            covered: signal(0),
            covering_parent: Cell::new(false),
            typing: RefCell::new((String::new(), None)),
            panel: element_ref(),
            viewport: element_ref(),
            panel_focused: signal(false),
            viewport_focused: signal(false),
            regions: signal(false),
            leave: RefCell::new(close),
            close_child: RefCell::new(Vec::new()),
            movement: Cell::new(0),
            focus_pending: Cell::new(false),
            tab_blur: Cell::new(false),
        }));
        let collect = context.clone();
        let reorder = context.clone();
        let order = watch_order(
            move || collect.0.rows.borrow().iter().map(|row| row.node).collect(),
            move |order| {
                let old = reorder.0.rows.borrow().clone();
                *reorder.0.rows.borrow_mut() = order
                    .iter()
                    .filter_map(|&index| old.get(index).cloned())
                    .collect();
                reorder.flush_pending();
            },
        );
        context.0.order.replace(Some(order));
        let panel = context.0.panel_focused;
        let panel_entered = context.clone();
        context.0.panel.on_focus_in(move || {
            panel.set(true);
            panel_entered.0.focus_pending.set(false);
            panel_entered.0.tab_blur.set(false);
        });
        let blurred = context.clone();
        context.0.panel.on_focus_out(move || {
            panel.set(false);
            if blurred.0.tab_blur.replace(false) {
                return;
            }
            let blurred = blurred.clone();
            after_answer(move || {
                if blurred.is_open()
                    && !blurred.0.panel_focused.get_untracked()
                    && !blurred.0.focus_pending.get()
                    && blurred.0.shared.active.get_untracked() == blurred.0.id
                {
                    blurred.leave(OpenChangeReason::Focus);
                }
            });
        });
        let viewport = context.0.viewport_focused;
        let entered = context.clone();
        context.0.viewport.on_focus_in(move || {
            viewport.set(true);
            entered.0.focus_pending.set(false);
            entered.0.shared.active.set(entered.0.id);
        });
        let region_entered = context.clone();
        context.0.viewport.on_focus_out(move || {
            viewport.set(false);
            if region_entered.0.panel_focused.get_untracked() {
                region_entered.0.focus_pending.set(false);
            }
        });
        let lifecycle = context.clone();
        let was_open = Cell::new(false);
        effect(move || {
            let first = !lifecycle.0.initialized.replace(true);
            if lifecycle.0.open.get() {
                was_open.set(true);
                if !lifecycle.0.passive_open.get() {
                    lifecycle.0.shared.active.set(lifecycle.0.id);
                }
                lifecycle.0.typing.borrow_mut().0.clear();
                if !first
                    && lifecycle.0.pending.get().is_none()
                    && !lifecycle.0.pointer_open.get()
                    && !lifecycle.0.passive_open.get()
                {
                    lifecycle.0.pending.set(Some(false));
                }
                let ready = lifecycle.clone();
                after_answer(move || ready.flush_pending());
            } else {
                if lifecycle.0.shared.active.get_untracked() == lifecycle.0.id {
                    lifecycle
                        .0
                        .shared
                        .active
                        .set(lifecycle.0.parent.as_ref().map_or(0, |p| p.0.id));
                }
                lifecycle.0.current.set(None);
                lifecycle.0.focused.set(None);
                lifecycle.0.pending.set(None);
                lifecycle.0.pointer_open.set(false);
                lifecycle.0.passive_open.set(false);
                lifecycle.0.tab_blur.set(false);
                if was_open.replace(false) && lifecycle.0.parent.is_none() {
                    lifecycle.0.shared.pointer_drag_open.set(false);
                }
                let closed = lifecycle.clone();
                after_answer(move || {
                    if !closed.is_open() {
                        closed.0.focus_pending.set(false);
                    }
                });
                lifecycle.close_child(OpenChangeReason::Cancel);
            }
        });
        context.bind_keys();
        context
    }

    // Deferred focus work can run after an entire submenu has unmounted.
    fn is_open(&self) -> bool {
        untracked(|| self.0.open.try_get()) == Some(true)
    }

    pub(crate) fn panel(&self) -> ElementRef {
        self.0.panel
    }
    pub(crate) fn owns_focus(&self) -> bool {
        self.0.panel_focused.get_untracked() || self.0.focus_pending.get()
    }
    pub(crate) fn set_leave(&self, leave: Close) {
        self.0.leave.replace(leave);
    }
    pub(crate) fn set_close_child(&self, close: Close) {
        let id = self.0.shared.next.get();
        self.0.shared.next.set(id + 1);
        self.0.close_child.borrow_mut().push((id, close));
        let level = Rc::downgrade(&self.0);
        cleanup(move || {
            if let Some(level) = level.upgrade() {
                level.close_child.borrow_mut().retain(|(key, _)| *key != id);
            }
        });
    }
    pub(crate) fn close(&self, reason: OpenChangeReason) {
        self.0.shared.pointer_drag_open.set(false);
        (self.0.shared.close)(reason);
    }
    pub(crate) fn begin_pointer_drag(&self) {
        self.0.shared.pointer_drag_open.set(true);
    }
    pub(crate) fn clear_pointer_drag(&self) {
        self.0.shared.pointer_drag_open.set(false);
    }
    pub(crate) fn take_pointer_drag(&self) -> bool {
        self.0.shared.pointer_drag_open.replace(false)
    }
    /// Actions may remove their row before their callback continuation runs.
    pub(crate) fn with_root_owner<R>(&self, f: impl FnOnce() -> R) -> R {
        self.0.shared.owner.run(f)
    }
    pub(crate) fn leave(&self, reason: OpenChangeReason) {
        self.set_covering_parent(false);
        if reason != OpenChangeReason::Focus
            && let Some(parent) = &self.0.parent
        {
            // Left/Escape remove the focused child before the platform
            // applies its trigger-focus command in the parent level.
            parent.0.focus_pending.set(true);
        }
        (self.0.leave.borrow().clone())(reason);
    }
    pub(crate) fn focus_first(&self) {
        self.0.passive_open.set(false);
        self.0.pointer_open.set(false);
        self.0.pending.set(Some(false));
        self.flush_pending();
    }
    pub(crate) fn focus_last(&self) {
        self.0.passive_open.set(false);
        self.0.pointer_open.set(false);
        self.0.pending.set(Some(true));
        self.flush_pending();
    }

    /// Pointer opening focuses the menu container without selecting a row.
    pub(crate) fn focus_menu(&self) {
        self.0.passive_open.set(false);
        self.0.pointer_open.set(true);
        self.0.pending.set(None);
        let menu = self.clone();
        after_answer(move || menu.flush_pending());
    }
    /// Hover can reveal a submenu while its parent retains keyboard focus.
    pub(crate) fn open_hover(&self) {
        self.0.passive_open.set(true);
        self.0.pointer_open.set(false);
        self.0.pending.set(None);
    }
    pub(crate) fn is_covered(&self) -> bool {
        self.0.covered.get() > 0
    }
    fn set_covering_parent(&self, should_cover: bool) {
        let Some(parent) = &self.0.parent else {
            return;
        };
        let was_covering = self.0.covering_parent.get();
        if should_cover == was_covering {
            return;
        }
        self.0.covering_parent.set(should_cover);
        let covered = parent.0.covered;
        if let Some(count) = untracked(|| covered.try_get()) {
            let next = if should_cover {
                count.saturating_add(1)
            } else {
                count.saturating_sub(1)
            };
            covered.try_set(next);
        }
    }
    fn cover_parent(&self, active: impl Fn() -> bool + 'static) {
        if self.0.parent.is_none() {
            return;
        }
        let ctx_effect = self.clone();
        effect(move || {
            ctx_effect.set_covering_parent(active());
        });
        let ctx_cleanup = self.clone();
        cleanup(move || {
            ctx_cleanup.set_covering_parent(false);
        });
    }
    pub(crate) fn register(
        &self,
        node: ElementRef,
        label: Rc<dyn Fn() -> Option<SharedString>>,
        disabled: Rc<dyn Fn() -> bool>,
        activate: Action,
        submenu: Option<Action>,
    ) -> MenuRow {
        let id = self.0.shared.next.get();
        self.0.shared.next.set(id + 1);
        self.0.rows.borrow_mut().push(Row {
            id,
            node,
            label,
            disabled: disabled.clone(),
            activate,
            submenu,
        });
        let availability = self.clone();
        effect(move || {
            let _ = disabled();
            if availability.0.pending.get().is_some() {
                let ready = availability.clone();
                after_answer(move || ready.flush_pending());
            }
        });
        if let Some(order) = self.0.order.borrow().as_ref() {
            order.invalidate();
        }
        let entered = self.clone();
        node.on_focus_in(move || {
            entered.0.focus_pending.set(false);
            let changed = entered.0.current.get_untracked() != Some(id);
            entered.0.current.set(Some(id));
            entered.0.focused.set(Some(id));
            entered.0.shared.active.set(entered.0.id);
            if changed {
                entered.close_child(OpenChangeReason::Focus);
            }
        });
        let left = self.clone();
        node.on_focus_out(move || {
            if left.0.focused.get_untracked() == Some(id) {
                left.0.focused.set(None);
            }
        });
        let removed = self.clone();
        cleanup(move || {
            removed.0.rows.borrow_mut().retain(|row| row.id != id);
            if let Some(order) = removed.0.order.borrow().as_ref() {
                order.invalidate();
            }
            if untracked(|| removed.0.current.try_get()) == Some(Some(id)) {
                removed.0.current.try_set(None);
                removed.0.pending.set(Some(false));
                let ready = removed.clone();
                after_answer(move || ready.flush_pending());
            }
        });
        let ready = self.clone();
        after_answer(move || ready.flush_pending());
        MenuRow {
            context: self.clone(),
            id,
        }
    }

    fn close_child(&self, reason: OpenChangeReason) {
        for (_, close) in self.0.close_child.borrow().clone() {
            close(reason);
        }
    }
    fn navigable(&self) -> Vec<Row> {
        self.0.rows.borrow().clone()
    }
    fn flush_pending(&self) {
        if !self.is_open() {
            return;
        }
        let Some(last) = self.0.pending.get() else {
            if self.0.pointer_open.get() && self.0.current.get_untracked().is_none() {
                self.0.viewport.focus();
            }
            return;
        };
        let rows = self.navigable();
        let row = if last { rows.last() } else { rows.first() };
        if let Some(row) = row.filter(|row| row.node.node().is_some()) {
            self.0.pending.set(None);
            self.focus(row.id, true);
        } else {
            self.0.viewport.focus();
        }
    }
    fn focus(&self, id: u64, reveal: bool) {
        let row = self.navigable().into_iter().find(|row| row.id == id);
        let Some(row) = row else {
            return;
        };
        if self.0.current.get_untracked() != Some(id) {
            self.close_child(if reveal {
                OpenChangeReason::Focus
            } else {
                OpenChangeReason::Hover
            });
        }
        self.0.current.set(Some(id));
        self.0.focus_pending.set(true);
        self.0.shared.active.set(self.0.id);
        self.0.movement.set(self.0.movement.get() + 1);
        let context = self.clone();
        // The focusable binding must reach the node before the focus command.
        after_answer(move || {
            if context.is_open() && context.0.current.get_untracked() == Some(id) {
                row.node.focus();
                if context.0.focused.get_untracked() == Some(id)
                    && context.0.panel_focused.get_untracked()
                {
                    context.0.focus_pending.set(false);
                }
                if reveal {
                    row.node.reveal(
                        RevealOptions::default()
                            .vertical(ScrollAlignment::Nearest)
                            .animated(false),
                    );
                }
            }
        });
    }
    fn step(&self, step: isize) {
        let rows = self.navigable();
        if rows.is_empty() {
            return;
        }
        let current = self.0.current.get_untracked();
        let at = rows.iter().position(|row| Some(row.id) == current);
        let next = match at {
            Some(at) => (at as isize + step).rem_euclid(rows.len() as isize) as usize,
            None if step < 0 => rows.len() - 1,
            None => 0,
        };
        self.focus(rows[next].id, true);
    }
    fn page(&self, forward: bool) {
        let rows = self.navigable();
        if rows.is_empty() {
            return;
        }
        let current = self.0.current.get_untracked();
        let index = rows
            .iter()
            .position(|row| Some(row.id) == current)
            .unwrap_or(if forward { 0 } else { rows.len() - 1 });
        let token = self.0.movement.get() + 1;
        self.0.movement.set(token);
        let menu = self.clone();
        spawn(async move {
            let viewport = menu.0.viewport.measure().await;
            let origin = rows[index].node.measure().await;
            let mut chosen = if forward {
                (index + 10).min(rows.len() - 1)
            } else {
                index.saturating_sub(10)
            };
            if let (Some(viewport), Some(origin)) = (viewport, origin) {
                let target = origin.page.y.0
                    + if forward {
                        viewport.frame.size.height.0
                    } else {
                        -viewport.frame.size.height.0
                    };
                let mut best = f32::INFINITY;
                for (at, row) in rows.iter().enumerate() {
                    if forward && at <= index || !forward && at >= index {
                        continue;
                    }
                    if let Some(bounds) = row.node.measure().await {
                        let distance = (bounds.page.y.0 - target).abs();
                        if distance < best {
                            best = distance;
                            chosen = at;
                        }
                    }
                }
            }
            if menu.0.movement.get() == token {
                menu.focus(rows[chosen].id, true);
            }
        });
    }
    fn choose(&self, submenu_only: bool) {
        let current = self.0.current.get_untracked();
        let row = self
            .navigable()
            .into_iter()
            .find(|row| Some(row.id) == current);
        if let Some(row) = row {
            if (row.disabled)() {
                return;
            }
            if let Some(submenu) = row.submenu {
                submenu();
            } else if !submenu_only {
                (row.activate)();
            }
        }
    }
    fn type_ahead(&self, character: char) {
        let at = now();
        let query = {
            let mut typing = self.0.typing.borrow_mut();
            if typing
                .1
                .is_none_or(|last| at.duration_since(last) > Duration::from_millis(1000))
            {
                typing.0.clear();
            }
            typing.1 = Some(at);
            typing.0.extend(character.to_lowercase());
            let repeated = typing.0.chars().all(|c| Some(c) == typing.0.chars().next());
            if repeated {
                character.to_lowercase().collect::<String>()
            } else {
                typing.0.clone()
            }
        };
        let rows = self.navigable();
        if rows.is_empty() {
            return;
        }
        let current = self.0.current.get_untracked();
        let start = rows
            .iter()
            .position(|row| Some(row.id) == current)
            .map_or(0, |at| (at + 1) % rows.len());
        for delta in 0..rows.len() {
            let row = &rows[(start + delta) % rows.len()];
            if (row.label)()
                .is_some_and(|label| label.trim_start().to_lowercase().starts_with(&query))
            {
                self.focus(row.id, true);
                break;
            }
        }
    }
    fn region_ancestor(&self) -> Option<Self> {
        if self.0.regions.get_untracked() {
            Some(self.clone())
        } else {
            self.0.parent.as_ref().and_then(Self::region_ancestor)
        }
    }
    fn bind_keys(&self) {
        let context = self.clone();
        effect(move || {
            if !context.0.open.get() || context.0.shared.active.get() != context.0.id {
                return;
            }
            let in_menu = context.0.viewport_focused.get();
            if in_menu {
                for (key, step) in [("up", -1), ("down", 1)] {
                    let menu = context.clone();
                    on_key_with(
                        key,
                        KeyOptions {
                            when: When::NotEditing,
                            repeat: true,
                            ..Default::default()
                        },
                        move |_| menu.step(step),
                    );
                }
                for (key, forward) in [("pageup", false), ("pagedown", true)] {
                    let menu = context.clone();
                    on_key_with(
                        key,
                        KeyOptions {
                            when: When::NotEditing,
                            repeat: true,
                            ..Default::default()
                        },
                        move |_| menu.page(forward),
                    );
                }
                for (key, last) in [("home", false), ("end", true)] {
                    let menu = context.clone();
                    on_key_with(
                        key,
                        KeyOptions {
                            when: When::NotEditing,
                            repeat: true,
                            ..Default::default()
                        },
                        move |_| {
                            if last {
                                menu.focus_last()
                            } else {
                                menu.focus_first()
                            }
                        },
                    );
                }
                if context.0.current.get().is_some() {
                    for key in ["enter", "space"] {
                        let menu = context.clone();
                        on_key_with(
                            key,
                            KeyOptions {
                                when: When::NotEditing,
                                repeat: false,
                                ..Default::default()
                            },
                            move |_| menu.choose(false),
                        );
                    }
                }
                let menu = context.clone();
                on_key_with(
                    if super::field::effective_rtl() {
                        "left"
                    } else {
                        "right"
                    },
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: false,
                        ..Default::default()
                    },
                    move |_| menu.choose(true),
                );
                if context.0.parent.is_some() {
                    let menu = context.clone();
                    on_key_with(
                        if super::field::effective_rtl() {
                            "right"
                        } else {
                            "left"
                        },
                        KeyOptions {
                            when: When::NotEditing,
                            repeat: false,
                            ..Default::default()
                        },
                        move |_| menu.leave(OpenChangeReason::Cancel),
                    );
                }
                let menu = context.clone();
                on_key_char(
                    KeyOptions {
                        repeat: false,
                        ..Default::default()
                    },
                    move |chars| {
                        for c in chars.chars() {
                            menu.type_ahead(c);
                        }
                    },
                );
            }
            if !context.0.regions.get() && context.0.panel_focused.get() {
                for key in ["tab", "shift+tab"] {
                    let menu = context.clone();
                    on_key_with(
                        key,
                        KeyOptions {
                            when: When::Always,
                            pass_through: true,
                            ..Default::default()
                        },
                        move |_| {
                            if let Some(region) =
                                menu.0.parent.as_ref().and_then(Self::region_ancestor)
                            {
                                // Closing a flyout briefly removes the focused node
                                // before native Tab continues from its parent row.
                                // Keep the containing dialog through that handoff.
                                region.0.focus_pending.set(true);
                                let mut level = Some(menu.clone());
                                while let Some(current) = level {
                                    if current.0.id == region.0.id {
                                        break;
                                    }
                                    current.leave(OpenChangeReason::Focus);
                                    level = current.0.parent.clone();
                                }
                                after_answer(move || {
                                    if untracked(|| region.0.panel_focused.try_get()) == Some(true)
                                    {
                                        region.0.focus_pending.set(false);
                                    }
                                });
                            } else {
                                // The same native Tab also reports blur. A
                                // controlled owner may reject this close, so
                                // blur must not request that close a second time.
                                let mut level = Some(menu.clone());
                                while let Some(current) = level {
                                    current.0.tab_blur.set(true);
                                    level = current.0.parent.clone();
                                }
                                menu.close(OpenChangeReason::Focus);
                            }
                        },
                    );
                }
            }
        });
    }
}

pub(crate) fn menu_row_visibility(view: View, context: Option<MenuSurfaceContext>) -> View {
    let visible = context.clone();
    let pointer = context.clone();
    view.style_when(
        move || context.as_ref().is_some_and(|context| context.is_covered()),
        |style| style.invisible(),
    )
    .accessibility_elements_hidden(move || {
        visible.as_ref().is_some_and(|context| context.is_covered())
    })
    .pointer_events(move || {
        if pointer.as_ref().is_some_and(|context| context.is_covered()) {
            PointerEvents::None
        } else {
            PointerEvents::Auto
        }
    })
}

/// An item's registration; binding focusability makes one row a Tab stop.
#[derive(Clone)]
pub(crate) struct MenuRow {
    context: MenuSurfaceContext,
    id: u64,
}
impl MenuRow {
    /// Register a selectable item and bind keyboard and pointer activation to its view.
    pub(crate) fn selectable_view(
        context: Option<MenuSurfaceContext>,
        label: Signal<Option<SharedString>>,
        disabled: impl Fn() -> bool + Copy + 'static,
        activate: impl Fn(PressEvent) + 'static,
    ) -> View {
        let node = element_ref();
        let activate = Rc::new(activate);
        let row = context.as_ref().map(|context| {
            let activate = activate.clone();
            context.register(
                node,
                Rc::new(move || label.get()),
                Rc::new(disabled),
                Rc::new(move || activate(PressEvent::default())),
                None,
            )
        });
        let tab = row.clone();
        let hover = row.clone();
        let up_row = row.clone();
        let activate_up = activate.clone();
        interaction::interactive_cursor(
            menu_row_visibility(view(), context)
                .element_ref(&node)
                .optional_label(label)
                .project_data("disabled", disabled)
                .focusable(move || tab.as_ref().is_none_or(|row| row.is_tab_stop()))
                .capture_keys(interaction::disabled_activation_key_capture())
                .on_mouse_enter(move |_: &MouseEvent| {
                    if !untracked(disabled)
                        && let Some(row) = &hover
                    {
                        row.hover();
                    }
                })
                .on_mouse_up(move |event: &MouseEvent| {
                    if event.button == Some(nsh_core::MouseButton::Left)
                        && let Some(row) = &up_row
                        && row.context.take_pointer_drag()
                        && !untracked(disabled)
                    {
                        row.pressed();
                        activate_up(PressEvent {
                            position: event.position,
                            page_position: event.page_position,
                            modifiers: event.modifiers,
                            clicks: 1,
                        });
                    }
                })
                .on_press(move |event: &PressEvent| {
                    if let Some(row) = &row {
                        row.context.clear_pointer_drag();
                    }
                    if untracked(disabled) {
                        return;
                    }
                    if let Some(row) = &row {
                        row.pressed();
                    }
                    activate(*event);
                }),
            move || !disabled(),
        )
    }

    pub(crate) fn is_tab_stop(&self) -> bool {
        if self.context.is_covered() {
            return false;
        }
        self.context.0.shared.active.get() == self.context.0.id
            && self.context.0.current.get() == Some(self.id)
    }
    pub(crate) fn hover(&self) {
        self.context.focus(self.id, false);
    }
    /// Pointer presses need not have been preceded by a mouse-enter event.
    pub(crate) fn pressed(&self) {
        self.context.focus(self.id, true);
    }
}

/// Placement of one mounted level. Header and footer are outside the scroll area.
#[derive(Clone)]
pub(crate) struct MenuSurfaceOptions {
    pub test_id: Option<SharedString>,
    pub anchor: ElementRef,
    pub parent_panel: Option<ElementRef>,
    pub sheet: bool,
    pub drill_in: bool,
    pub placement: Reactive<Placement>,
    pub align: Reactive<Align>,
    pub offset: Points,
    pub margin: Points,
    pub width: Reactive<Option<DefiniteLength>>,
    pub max_height: Reactive<Points>,
    pub has_regions: bool,
    pub popup_style: Style,
    pub backdrop_style: Style,
    pub on_hover: Option<Rc<dyn Fn(bool)>>,
    pub label: Reactive<Option<SharedString>>,
}

#[derive(Clone, Copy)]
pub(crate) struct MenuSurfacePresence {
    pub(crate) presence: theme::LayerPresence,
    pub(crate) is_open: Memo<bool>,
}

pub(crate) fn render_menu_surface(
    context: MenuSurfaceContext,
    options: MenuSurfaceOptions,
    header: Content,
    items: Content,
    footer: Content,
) -> AnyElement {
    context.0.regions.set(options.has_regions);
    let default_label: SharedString = if locale().language() == "zh" {
        "菜单".into()
    } else {
        "Menu".into()
    };
    let menu_label = options.label.clone();
    let external_presence = use_context::<MenuSurfacePresence>();
    let closing = move || external_presence.is_some_and(|p| !p.is_open.get());
    if options.drill_in {
        context.cover_parent(move || !closing());
    }
    let back_label = if locale().language() == "zh" {
        "返回"
    } else {
        "Back"
    };
    let popup_style = options.popup_style.then(&Style::from(
        super::button::ButtonElevation::Low.style(
            nsh_core::element::StyleRefinement::default()
                .bg(theme::background_popover())
                .border(px(0.))
                .rounded(theme::radius_container())
                .text_color(theme::portal_foreground()),
        ),
    ));
    let available_height = signal(None::<Points>);
    let dismiss = context.clone();
    let outside = context.clone();
    let panel = context.panel();
    let panel_id = context.panel_id();
    let test_id = options.test_id.clone();
    let menu_label_for_content = menu_label.clone();
    let default_label_for_content = default_label.clone();
    let drill_in = options.drill_in;
    let menu_context = context.clone();
    let build_content: Rc<dyn Fn() -> View> = Rc::new(move || {
        let label_for_scroll = menu_label_for_content.clone();
        let default_for_scroll = default_label_for_content.clone();
        let menu = scroll()
            .when_some(test_id.as_deref(), |menu, id| menu.test_id(id))
            .element_ref(&menu_context.0.viewport)
            .role(AccessibilityRole::Menu)
            .label(move || {
                label_for_scroll
                    .get()
                    .unwrap_or_else(|| default_for_scroll.clone())
            })
            .focusable({
                let context = menu_context.clone();
                move || context.0.current.get().is_none() && !context.is_covered()
            })
            .bounces(false)
            .scrollbar(false)
            .min_h(px(0.))
            .flex_shrink(1.)
            .gap(px(2.))
            .keyboard_taps(KeyboardTaps::Handled)
            .child(items());
        let back = menu_context.clone();
        view()
            .flex_col()
            .min_h(px(0.))
            .flex_shrink(1.)
            .overflow_hidden()
            .when(drill_in, |frame| {
                frame.child(
                    crate::button(back_label)
                        .variant(crate::ButtonVariant::Ghost)
                        .on_click(move || back.leave(OpenChangeReason::Cancel)),
                )
            })
            .child(region_frame(menu_context.clone(), header()))
            .child(menu)
            .child(region_frame(menu_context.clone(), footer()))
    });
    if options.sheet {
        let visible = context.clone();
        let dismissed = context.clone();
        let entered = options.on_hover.clone();
        let left = options.on_hover.clone();
        let popup_style = popup_style.clone();
        let max_height = options.max_height.clone();
        let sheet_label = menu_label.clone();
        let sheet_default_label = default_label.clone();
        let build_content_sheet = Rc::clone(&build_content);
        let sheet = nsh_base::sheet()
            .open(move || Some(visible.0.open.get()))
            .side(Placement::Bottom)
            .close_on_escape(true)
            .close_on_backdrop_press(true)
            .close_on_swipe(true)
            .accessibility_label(move || {
                Some(
                    sheet_label
                        .get()
                        .unwrap_or_else(|| sheet_default_label.clone()),
                )
            })
            .backdrop_style(move |style| {
                style.bg(options
                    .backdrop_style
                    .background_color()
                    .unwrap_or_else(|| AdaptiveColor::rgb(0, 0).opacity(0.45)))
            })
            .on_open_change(move |event: &nsh_base::SheetEvent| {
                if let nsh_base::SheetEvent::OpenChange(false, reason) = event {
                    dismissed.leave(*reason);
                }
            })
            .child(super::table::layer_content(move || {
                let entered = entered.clone();
                let left = left.clone();
                let max_height = max_height.clone();
                build_content_sheet()
                    .inline_style(popup_style.clone())
                    .element_ref(&panel)
                    .native_id(&panel_id)
                    .max_h(move || max_height.get())
                    .on_mouse_enter(move |_: &MouseEvent| {
                        if let Some(entered) = &entered {
                            entered(true);
                        }
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        if let Some(left) = &left {
                            left(false);
                        }
                    })
            }));
        return sheet.into_element();
    }
    let entered = options.on_hover.clone();
    let left = options.on_hover.clone();
    let popup_up = context.clone();
    let popup_entered = external_presence
        .map(|p| p.presence.entered)
        .unwrap_or_else(|| {
            let sig = signal(reduce_motion() && is_desktop());
            let popup_enter_task = std::rc::Rc::new(std::cell::RefCell::new(None::<Spawned<()>>));
            if !sig.get_untracked() {
                *popup_enter_task.borrow_mut() = theme::schedule_enter_frame(move || {
                    sig.try_set(true);
                });
            }
            let popup_enter_cleanup = popup_enter_task.clone();
            cleanup(move || {
                if let Some(task) = popup_enter_cleanup.borrow_mut().take() {
                    task.cancel();
                }
            });
            sig
        });
    let placement_for_motion = options.placement.clone();
    let motion_placement = move || match placement_for_motion.get() {
        Placement::Top => theme::LayerMotionPlacement::Above,
        Placement::Bottom => theme::LayerMotionPlacement::Below,
        Placement::Left => {
            if effective_rtl() {
                theme::LayerMotionPlacement::End
            } else {
                theme::LayerMotionPlacement::Start
            }
        }
        Placement::Right => {
            if effective_rtl() {
                theme::LayerMotionPlacement::Start
            } else {
                theme::LayerMotionPlacement::End
            }
        }
    };
    let frozen_bounds = signal(None::<Bounds<Points>>);
    let drill_bounds = if options.drill_in {
        options.parent_panel.map(|parent| {
            let bounds = signal(None::<Bounds<Points>>);
            spawn(async move {
                bounds.set(parent.measure().await.map(|measurement| Bounds {
                    origin: measurement.page,
                    size: measurement.frame.size,
                }));
            });
            bounds
        })
    } else {
        None
    };
    let popup_anchor = options.anchor;
    let popup_parent_panel = options.parent_panel;
    let popup_placement = options.placement.clone();
    let popup_align = options.align.clone();
    let popup_offset = options.offset;
    let popup_margin = options.margin;
    let popup_width = options.width.clone();
    let popup_max_height = options.max_height.clone();
    let popup_has_regions = options.has_regions;
    let popup_sheet = options.sheet;
    let popup_drill_in = options.drill_in;
    let make_popup = move |is_exiting: bool| -> Overlay {
        let exit_entered = is_exiting.then(super::anchored_overlay::exiting_entered);
        let mut popup = if popup_drill_in {
            overlay()
                .closing(closing)
                .pointer_events(move || {
                    if is_exiting || closing() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .accessibility_elements_hidden(move || is_exiting || closing())
        } else {
            let anchor_source = match popup_parent_panel {
                Some(edges) => super::anchored_overlay::AnchorSource::Beside {
                    anchor: popup_anchor,
                    edges,
                },
                None => super::anchored_overlay::AnchorSource::Content(popup_anchor),
            };
            let width_for_min = popup_width.clone();
            super::anchored_overlay::AnchoredOverlay::new(anchor_source, closing)
                .placement(popup_placement.clone())
                .align(popup_align.clone())
                .offset(popup_offset)
                .margin(popup_margin)
                .frozen_bounds(frozen_bounds)
                .on_position(move |position| {
                    available_height.set(Some(position.available.height));
                })
                .build()
                .min_w(move || {
                    width_for_min
                        .get()
                        .map(Length::from)
                        .unwrap_or(Length::Auto)
                })
        };
        let popup_label = menu_label.clone();
        let popup_default_label = default_label.clone();
        let motion_placement = motion_placement.clone();
        let max_height_for_panel = popup_max_height.clone();
        if !is_exiting {
            let entered = entered.clone();
            let left = left.clone();
            let popup_up = popup_up.clone();
            let dismiss = dismiss.clone();
            popup = popup
                .element_ref(&panel)
                .native_id(&panel_id)
                .on_mouse_enter(move |_: &MouseEvent| {
                    if let Some(entered) = &entered {
                        entered(true);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    if let Some(left) = &left {
                        left(false);
                    }
                })
                .on_mouse_up(move |event: &MouseEvent| {
                    if event.button == Some(nsh_core::MouseButton::Left) {
                        popup_up.clear_pointer_drag();
                    }
                })
                .on_cancel(move || dismiss.leave(OpenChangeReason::Cancel));
            if !popup_has_regions {
                let outside = outside.clone();
                popup = popup.on_press_outside(move |_: &Point<Points>| {
                    outside.leave(OpenChangeReason::PressOutside)
                });
            }
        }
        popup = popup
            .flex_col()
            .role(if popup_has_regions || popup_sheet {
                AccessibilityRole::Dialog
            } else {
                AccessibilityRole::Group
            })
            .label(move || {
                popup_label
                    .get()
                    .unwrap_or_else(|| popup_default_label.clone())
            })
            .inline_style(popup_style.clone())
            .style_with(move |s| {
                let entered = match exit_entered {
                    Some(sig) => sig.get(),
                    None => popup_entered.get(),
                };
                theme::layer_enter_style(s, entered, motion_placement(), effective_rtl())
            })
            .max_h(move || {
                let max_h = max_height_for_panel.get();
                match available_height.get() {
                    Some(avail) => avail.min(max_h).max(px(80.)),
                    None => max_h.min(px((window().height.0 - 16.).max(120.))),
                }
            })
            .max_w(relative(1.))
            .overflow_hidden();
        if let Some(bounds) = drill_bounds {
            let max_height_for_drill = popup_max_height.clone();
            popup = popup
                .left(move || bounds.get().map(|bounds| bounds.origin.x).unwrap_or(px(0.)))
                .top(move || bounds.get().map(|bounds| bounds.origin.y).unwrap_or(px(0.)))
                .h(move || {
                    bounds
                        .get()
                        .map(|bounds| bounds.size.height)
                        .unwrap_or_else(|| max_height_for_drill.get())
                })
                .w(move || {
                    bounds
                        .get()
                        .map(|bounds| bounds.size.width)
                        .unwrap_or(px(240.))
                });
        }
        let build_content = Rc::clone(&build_content);
        popup.child(super::table::layer_content(move || build_content()))
    };
    if options.has_regions {
        let close = context.clone();
        let backdrop_style = options.backdrop_style;
        let make_backdrop = move || {
            let backdrop_up = context.clone();
            let backdrop_leave = context.clone();
            interaction::non_button_pointer_activate(
                view()
                    .absolute()
                    .inset_0()
                    .inline_style(backdrop_style.clone())
                    .on_mouse_up(move |event: &MouseEvent| {
                        if event.button == Some(nsh_core::MouseButton::Left) {
                            backdrop_up.clear_pointer_drag();
                        }
                    }),
                || false,
                move |_| backdrop_leave.leave(OpenChangeReason::BackdropPress),
            )
        };
        super::anchored_overlay::anchored_modal(
            move || !closing(),
            Some(ModalPresentation::FullScreen),
            move || close.leave(OpenChangeReason::Cancel),
            make_backdrop,
            make_popup,
        )
    } else {
        make_popup(false).into_element()
    }
}

fn region_frame(context: MenuSurfaceContext, content: AnyElement) -> impl IntoElement {
    let hidden = context.clone();
    let visible = context.clone();
    view()
        .flex_shrink(0.)
        .style_with(move |style| {
            if hidden.is_covered() {
                style.invisible()
            } else {
                style
            }
        })
        .accessibility_elements_hidden(move || visible.is_covered())
        .pointer_events(move || {
            if context.is_covered() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(content)
}
