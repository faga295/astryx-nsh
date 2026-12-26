//! Accessible menu container and items for navigation heading popovers.
use super::{
    callback::CallbackProp,
    field::{effective_rtl, inline_row},
    interaction::{self, FocusRingTone},
    link_destination::LinkDestination,
    node_content::NodeContent,
};
use crate::{ButtonClickEvent, ButtonClickHandler, ContentRenderer, LinkComponentType, theme};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, LineHeight, NodeId, RevealOptions, ScrollAlignment,
    element::{KeyOptions, OrderWatch, open_url, watch_order},
    keymap::When,
    prelude::*,
    time::{Instant, now},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

/// Size scale for NavHeadingMenu and its child NavHeadingMenuItems.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum NavHeadingMenuSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl NavHeadingMenuSize {
    fn default_min_width(self) -> Points {
        px(match self {
            Self::Sm => 160.0,
            Self::Md => 200.0,
            Self::Lg => 240.0,
        })
    }

    fn item_padding(self) -> (Points, Points) {
        match self {
            Self::Sm => (px(4.0), px(8.0)),
            Self::Md => (px(8.0), px(8.0)),
            Self::Lg => (px(12.0), px(12.0)),
        }
    }
}

#[derive(Clone)]
pub(crate) struct NavHeadingCloseScope {
    /// Root heading owner so item activation continuations survive reactive `menu` slot rebuilds.
    pub owner: Owner,
    /// Whether the heading popover is logically open (`false` during Web exit fade).
    pub open: Signal<bool>,
    /// Closes the heading popover. `restore_focus == true` (e.g. Escape / replica close)
    /// uses overlapping dismissal and restores focus to the trigger after remount.
    pub close: Rc<dyn Fn(bool)>,
    /// Set to `true` when opened by click/keyboard; consumed reactively by `NavHeadingMenu`
    /// once its items register so focus lands on the first enabled item without timing races.
    pub want_focus_first: Signal<bool>,
    /// Tracks whether a `NavHeadingMenu` is mounted in the popover so custom menu content
    /// can fall back to focusing the replica header.
    pub menu_mounted: Signal<bool>,
    /// Incremented each time a `NavHeadingMenu` mounts inside this heading popover so an
    /// in-flight item activation can tell its menu was replaced by a reactive slot rebuild
    /// even before JS drops the detached subtree.
    pub menu_generation: Signal<u64>,
}

/// Returns the active custom router renderer (`as` prop or `<LinkProvider>`), if any.
pub(crate) fn custom_link_renderer(
    link_as: Option<LinkComponentType>,
) -> Option<ContentRenderer<super::link::LinkRenderProps>> {
    match crate::use_link_component(link_as) {
        LinkComponentType::Custom(renderer) => Some(renderer),
        LinkComponentType::Anchor => None,
    }
}

/// Composes a caller `onClick` handler with an optional Rust-side post-activation hook
/// (honoring synchronous `event.preventDefault()`) into a single JS-exportable `LinkClick`.
pub(crate) fn routed_link_click(
    caller: Option<ButtonClickHandler>,
    on_activate: Option<Rc<dyn Fn()>>,
) -> Option<super::link::LinkClick> {
    let Some(activate) = on_activate else {
        return caller.map(super::link::LinkClick::Caller);
    };
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<super::link::RoutedButtonClick>();
    let caller_rx = caller.clone();
    spawn(async move {
        while let Some(click) = rx.recv().await {
            if click.handled.is_none()
                && let Some(cb) = caller_rx.clone()
            {
                let _ = cb.call(click.event.clone()).await;
            }
            if !click.event.action_prevented() {
                activate();
            }
        }
    });
    Some(super::link::LinkClick::Button {
        sender: tx,
        handler: caller,
    })
}

pub(crate) struct CustomLinkOverlay {
    pub renderer: ContentRenderer<super::link::LinkRenderProps>,
    pub host: NodeId,
    pub key: String,
    pub href: SharedString,
    pub label: Option<SharedString>,
    pub target: Option<SharedString>,
    pub rel: Option<SharedString>,
    pub is_external_link: bool,
    pub tooltip: Option<SharedString>,
    pub min_height: f32,
    pub click_handler: Option<ButtonClickHandler>,
    pub on_activate: Option<Rc<dyn Fn()>>,
    pub current: Option<Memo<Option<AccessibilityCurrent>>>,
}

/// Renders a single-owner, full-box custom router link overlay over a pure visual container.
/// Uses JS-exportable non-breaking-space text (never `NodeContent::Native` or `NodeContent::Empty`)
/// so standard `<Link as="a">` and `<View role="link">` custom routers cover the full hit target
/// without collapsing to 0x0 or leaking hidden labels.
pub(crate) fn render_custom_link_overlay(cfg: CustomLinkOverlay) -> View {
    let render_host = if cfg.host != 0 {
        cfg.host
    } else {
        use_context::<super::link::LinkRenderHost>().map_or(cfg.host, |h| h.0)
    };
    let rel = super::link::anchor_rel(cfg.target.as_deref(), cfg.rel);
    let on_click = routed_link_click(cfg.click_handler, cfg.on_activate);
    // Non-breaking spaces give `.self_start()` native `<Link as="a">` wrappers a full-size
    // clickable box (clamped by `max_w(relative(1.))` + `overflow_hidden()`) while staying invisible.
    let spacer: SharedString = "\u{a0}".repeat(10).into();
    let props = super::link::LinkRenderProps {
        to: Some(LinkDestination::Path(cfg.href.clone())),
        href: Some(LinkDestination::Path(cfg.href)),
        target: cfg.target,
        rel,
        download: None,
        referrer_policy: None,
        label: cfg.label,
        children: NodeContent::Text(spacer),
        on_click,
        is_loading: false,
        is_disabled: false,
        is_external_link: cfg.is_external_link,
        new_tab_label: None,
        has_underline: false,
        is_standalone: false,
        tooltip: cfg.tooltip,
        text_type: crate::LinkTextType::default(),
        display: crate::TextDisplay::Inline,
        max_lines: 1,
        color: None,
        size: None,
        weight: None,
    };
    let mut overlay = view()
        .absolute()
        .inset_0()
        .w_full()
        .h_full()
        .overflow_hidden()
        .line_height(LineHeight::Points(px(cfg.min_height.max(16.0))));
    if let Some(current) = cfg.current {
        overlay = overlay.accessibility_state(move || AccessibilityState {
            current: current.get(),
            ..Default::default()
        });
    }
    overlay.child(cfg.renderer.render_snapshot(render_host, cfg.key, props))
}

/// Shared single-owner hover-intent, post-dismiss suppression, focus-tracking,
/// and Escape-dismissal controller for navigation overlays (`SideNavHeading`,
/// `TopNavHeading`, `TopNavMenu`, `TopNavMegaMenu`, and collapsed `SideNavItem` flyout).
#[derive(Clone, Copy)]
pub(crate) struct NavHoverController {
    pub open: Signal<bool>,
    trigger_hovered: Stored<bool>,
    panel_hovered: Stored<bool>,
    opened_by_hover: Stored<bool>,
    suppress_hover_reopen: Stored<bool>,
    suppress_reenter_until: Stored<Option<Instant>>,
    hover_gen: Stored<u64>,
    pub trigger_focused: Signal<bool>,
    pub panel_focused: Signal<bool>,
    panel_ref: Stored<Option<ElementRef>>,
}

impl NavHoverController {
    pub fn new(initial_open: bool) -> Self {
        Self {
            open: signal(initial_open),
            trigger_hovered: stored(false),
            panel_hovered: stored(false),
            opened_by_hover: stored(false),
            suppress_hover_reopen: stored(false),
            suppress_reenter_until: stored(None),
            hover_gen: stored(0u64),
            trigger_focused: signal(false),
            panel_focused: signal(false),
            panel_ref: stored(None),
        }
    }

    pub fn has_focus(&self) -> bool {
        self.trigger_focused.get() || self.panel_focused.get()
    }

    pub fn has_focus_untracked(&self) -> bool {
        self.trigger_focused.get_untracked() || self.panel_focused.get_untracked()
    }

    pub fn track_trigger(&self, trigger: ElementRef) {
        let ctrl = *self;
        trigger.on_focus_in(move || ctrl.trigger_focused.set(true));
        trigger.on_focus_out(move || ctrl.trigger_focused.set(false));
    }

    pub fn track_panel(&self, panel: ElementRef) {
        let ctrl = *self;
        self.panel_ref.replace(Some(panel));
        panel.on_focus_in(move || ctrl.panel_focused.set(true));
        panel.on_focus_out(move || ctrl.panel_focused.set(false));
    }

    pub fn cancel_timers(&self) -> u64 {
        let ticket = self.hover_gen.get().wrapping_add(1);
        self.hover_gen.replace(ticket);
        ticket
    }

    pub fn open_from_click(&self) {
        self.cancel_timers();
        self.opened_by_hover.replace(false);
        self.suppress_hover_reopen.replace(false);
        self.suppress_reenter_until.replace(None);
        self.open.set(true);
    }

    /// Explicitly closes the overlay (Escape, item selection, or outside click).
    /// Suppresses hover-reopen only if the pointer is currently resting on the trigger.
    pub fn dismiss(&self) {
        self.cancel_timers();
        self.opened_by_hover.replace(false);
        self.suppress_hover_reopen
            .replace(self.trigger_hovered.get());
        self.panel_hovered.replace(false);
        self.panel_focused.set(false);
        self.open.set(false);
    }

    /// Explicitly closes an overlapping-replica overlay (`SideNavHeading` / `TopNavHeading`)
    /// where unmounting the replica exposes the underlying trigger at the same coordinates,
    /// firing an immediate synthetic `mouseenter` that must not zombie-reopen the menu.
    pub fn dismiss_overlapping(&self) {
        self.dismiss();
        self.suppress_reenter_until
            .replace(Some(now() + Duration::from_millis(80)));
    }

    /// Closes programmatically (e.g. sibling mutex or controlled prop) without blocking future hover.
    pub fn close_external(&self) {
        self.cancel_timers();
        self.opened_by_hover.replace(false);
        self.panel_hovered.replace(false);
        self.panel_focused.set(false);
        self.open.set(false);
    }

    /// Promotes an active hover-open overlay to click-pinned mode.
    /// Returns `true` if it was hover-opened (and should stay open), `false` otherwise.
    pub fn confirm_hover_open(&self) -> bool {
        if self.open.get_untracked() && self.opened_by_hover.get() {
            self.cancel_timers();
            self.opened_by_hover.replace(false);
            self.suppress_hover_reopen.replace(false);
            self.suppress_reenter_until.replace(None);
            true
        } else {
            false
        }
    }

    /// Click on trigger:
    /// - If closed -> opens in click mode (stays open on mouse leave).
    /// - If opened by hover -> promotes to click mode (stays open on mouse leave).
    /// - If already opened by click -> dismisses.
    pub fn toggle_from_click(&self) -> bool {
        if self.open.get_untracked() {
            if self.confirm_hover_open() {
                true
            } else {
                self.dismiss();
                false
            }
        } else {
            self.open_from_click();
            true
        }
    }

    pub fn on_trigger_enter(&self, open_delay_ms: u64, on_open: Option<Rc<dyn Fn()>>) {
        self.trigger_hovered.replace(true);
        let ticket = self.cancel_timers();
        if let Some(until) = self.suppress_reenter_until.get() {
            self.suppress_reenter_until.replace(None);
            if now() < until {
                self.suppress_hover_reopen.replace(true);
                return;
            }
        }
        if self.suppress_hover_reopen.get() || self.open.get_untracked() {
            return;
        }
        let ctrl = *self;
        spawn(async move {
            if open_delay_ms > 0 {
                timer(Duration::from_millis(open_delay_ms)).await;
            }
            if ctrl.hover_gen.get() == ticket
                && ctrl.trigger_hovered.get()
                && !ctrl.suppress_hover_reopen.get()
                && !ctrl.open.get_untracked()
            {
                ctrl.opened_by_hover.replace(true);
                if let Some(cb) = &on_open {
                    cb();
                }
                ctrl.open.set(true);
            }
        });
    }

    pub fn on_trigger_leave(&self, hide_delay_ms: u64) {
        self.trigger_hovered.replace(false);
        self.suppress_hover_reopen.replace(false);
        self.suppress_reenter_until.replace(None);
        self.schedule_close(hide_delay_ms);
    }

    pub fn on_panel_enter(&self) {
        self.panel_hovered.replace(true);
        self.cancel_timers();
    }

    pub fn on_panel_leave(&self, hide_delay_ms: u64) {
        self.panel_hovered.replace(false);
        self.schedule_close(hide_delay_ms);
    }

    pub fn schedule_close(&self, hide_delay_ms: u64) {
        let ticket = self.cancel_timers();
        if !self.opened_by_hover.get() {
            return;
        }
        let ctrl = *self;
        spawn(async move {
            if hide_delay_ms > 0 {
                timer(Duration::from_millis(hide_delay_ms)).await;
            }
            if ctrl.hover_gen.get() == ticket
                && !ctrl.trigger_hovered.get()
                && !ctrl.panel_hovered.get()
                && ctrl.opened_by_hover.get()
            {
                ctrl.opened_by_hover.replace(false);
                ctrl.open.set(false);
            }
        });
    }

    pub fn bind_escape(
        &self,
        trigger_ref: ElementRef,
        enabled: impl Fn() -> bool + Copy + 'static,
        on_dismiss: Option<Rc<dyn Fn()>>,
    ) {
        self.bind_escape_inner(trigger_ref, enabled, on_dismiss, false);
    }

    pub fn bind_escape_overlapping(
        &self,
        trigger_ref: ElementRef,
        enabled: impl Fn() -> bool + Copy + 'static,
        on_dismiss: Option<Rc<dyn Fn()>>,
    ) {
        self.bind_escape_inner(trigger_ref, enabled, on_dismiss, true);
    }

    fn bind_escape_inner(
        &self,
        trigger_ref: ElementRef,
        enabled: impl Fn() -> bool + Copy + 'static,
        on_dismiss: Option<Rc<dyn Fn()>>,
        overlapping: bool,
    ) {
        let ctrl = *self;
        effect(move || {
            if !ctrl.open.get() || !enabled() {
                return;
            }
            let on_dismiss = on_dismiss.clone();
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| {
                    if !ctrl.open.get_untracked() {
                        return;
                    }
                    let had_focus = ctrl.has_focus_untracked();
                    if overlapping {
                        ctrl.dismiss_overlapping();
                    } else {
                        ctrl.dismiss();
                    }
                    if let Some(cb) = &on_dismiss {
                        cb();
                    }
                    if had_focus {
                        if overlapping {
                            if let Some(panel) = ctrl.panel_ref.get() {
                                trigger_ref.focus_back(panel);
                            } else {
                                trigger_ref.focus();
                            }
                        } else {
                            after_answer(move || trigger_ref.focus());
                        }
                    }
                },
            );
        });
    }
}

#[derive(Clone)]
struct NavMenuItemEntry {
    node: ElementRef,
    label: Rc<dyn Fn() -> Option<SharedString>>,
    disabled: Rc<dyn Fn() -> bool>,
    activate: Rc<dyn Fn()>,
}

#[derive(Clone)]
struct NavMenuFocus {
    open: Option<Signal<bool>>,
    items: Rc<RefCell<Vec<NavMenuItemEntry>>>,
    order: OrderWatch,
    changed: Signal<u64>,
    current: Signal<Option<ElementRef>>,
    focused: Signal<Option<ElementRef>>,
    menu_focused: Signal<bool>,
    typing: Rc<RefCell<(String, Option<Instant>)>>,
}

impl NavMenuFocus {
    fn new(open: Option<Signal<bool>>) -> Self {
        let items = Rc::new(RefCell::new(Vec::<NavMenuItemEntry>::new()));
        let changed = signal(0_u64);
        let current = signal(None::<ElementRef>);
        let focused = signal(None::<ElementRef>);
        let menu_focused = signal(false);
        let read = items.clone();
        let write = items.clone();
        let order = watch_order(
            move || read.borrow().iter().map(|entry| entry.node).collect(),
            move |order| {
                let previous = write.borrow().clone();
                *write.borrow_mut() = order
                    .iter()
                    .filter_map(|&idx| previous.get(idx).cloned())
                    .collect();
                changed.update(|n| *n += 1);
            },
        );
        Self {
            open,
            items,
            order,
            changed,
            current,
            focused,
            menu_focused,
            typing: Rc::new(RefCell::new((String::new(), None))),
        }
    }

    fn is_open(&self) -> bool {
        self.open.is_none_or(|sig| sig.get())
    }

    fn is_open_untracked(&self) -> bool {
        self.open
            .is_none_or(|sig| untracked(|| sig.try_get()).unwrap_or(false))
    }

    fn register(
        &self,
        node: ElementRef,
        label: Rc<dyn Fn() -> Option<SharedString>>,
        disabled: Rc<dyn Fn() -> bool>,
        activate: Rc<dyn Fn()>,
    ) {
        self.items.borrow_mut().push(NavMenuItemEntry {
            node,
            label,
            disabled,
            activate,
        });
        self.changed.update(|n| *n += 1);
        self.order.invalidate();

        let focus = self.clone();
        node.on_focus_in(move || {
            focus.current.set(Some(node));
            focus.focused.set(Some(node));
            focus.menu_focused.set(true);
        });
        let blur = self.clone();
        node.on_focus_out(move || {
            if blur.focused.try_get() == Some(Some(node)) {
                blur.focused.try_set(None);
            }
        });
        let removed = self.clone();
        cleanup(move || {
            removed.items.borrow_mut().retain(|entry| entry.node != node);
            if removed.current.try_get() == Some(Some(node)) {
                removed.current.try_set(None);
            }
            if removed.focused.try_get() == Some(Some(node)) {
                removed.focused.try_set(None);
            }
            if let Some(n) = removed.changed.try_get() {
                removed.changed.try_set(n + 1);
                removed.order.invalidate();
            }
        });
    }

    fn enabled(&self) -> Vec<NavMenuItemEntry> {
        self.items
            .borrow()
            .iter()
            .filter(|entry| !(entry.disabled)())
            .cloned()
            .collect()
    }

    fn tab_stop(&self) -> Option<ElementRef> {
        self.changed.get();
        let enabled = self.enabled();
        let current = self.current.get();
        enabled
            .iter()
            .find(|entry| Some(entry.node) == current)
            .or_else(|| enabled.first())
            .map(|entry| entry.node)
    }

    fn focus_node(&self, node: ElementRef) {
        self.current.set(Some(node));
        let current = self.current;
        let open_sig = self.open;
        after_answer(move || {
            if open_sig.is_none_or(|sig| sig.get_untracked())
                && untracked(|| current.try_get()) == Some(Some(node))
            {
                node.focus();
                node.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .animated(false),
                );
            }
        });
    }

    fn step(&self, delta: isize) {
        let rows = self.enabled();
        if rows.is_empty() {
            return;
        }
        let active = self.focused.get_untracked().or_else(|| self.current.get_untracked());
        let at = rows.iter().position(|entry| Some(entry.node) == active);
        let next = match at {
            Some(idx) => (idx as isize + delta).rem_euclid(rows.len() as isize) as usize,
            None if delta < 0 => rows.len() - 1,
            None => 0,
        };
        self.focus_node(rows[next].node);
    }

    fn focus_first(&self) -> bool {
        if let Some(first) = self.enabled().first() {
            self.focus_node(first.node);
            true
        } else {
            false
        }
    }

    fn focus_last(&self) {
        if let Some(last) = self.enabled().last() {
            self.focus_node(last.node);
        }
    }

    fn activate_focused(&self) {
        let active = self.focused.get_untracked().or_else(|| self.current.get_untracked());
        if let Some(entry) = self
            .enabled()
            .into_iter()
            .find(|entry| Some(entry.node) == active)
        {
            (entry.activate)();
        }
    }

    fn type_ahead(&self, ch: char) {
        let at = now();
        let query = {
            let mut typing = self.typing.borrow_mut();
            if typing
                .1
                .is_none_or(|last| at.duration_since(last) > Duration::from_millis(1000))
            {
                typing.0.clear();
            }
            typing.1 = Some(at);
            typing.0.extend(ch.to_lowercase());
            let repeated = typing
                .0
                .chars()
                .all(|c| Some(c) == typing.0.chars().next());
            if repeated {
                ch.to_lowercase().collect::<String>()
            } else {
                typing.0.clone()
            }
        };
        let rows = self.enabled();
        if rows.is_empty() {
            return;
        }
        let active = self.focused.get_untracked().or_else(|| self.current.get_untracked());
        let start = rows
            .iter()
            .position(|entry| Some(entry.node) == active)
            .map_or(0, |idx| (idx + 1) % rows.len());
        for offset in 0..rows.len() {
            let row = &rows[(start + offset) % rows.len()];
            if (row.label)()
                .is_some_and(|label| label.trim_start().to_lowercase().starts_with(&query))
            {
                self.focus_node(row.node);
                break;
            }
        }
    }
}

#[derive(Clone)]
pub(crate) struct NavHeadingMenuScope {
    owner: Option<Owner>,
    menu_generation: Option<(Signal<u64>, u64)>,
    pub size: Prop<NavHeadingMenuSize>,
    pub close: Rc<dyn Fn(bool)>,
    focus: NavMenuFocus,
}

/// Props for NavHeadingMenu.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct NavHeadingMenuProps {
    /// Menu items (typically NavHeadingMenuItem).
    pub children: Prop<Children>,
    /// Size scale controlling default minimum width and item padding. Defaults to `md`.
    #[prop(default)]
    pub size: Prop<NavHeadingMenuSize>,
    /// Explicit minimum width overriding the size default.
    pub min_width: Prop<Option<DefiniteLength>>,
    /// Optional close callback invoked on item selection or Escape (bridged with NavHeadingCloseScope).
    pub on_close: Prop<Option<CallbackProp>>,
}

/// Accessible menu container for navigation heading popovers.
#[component]
pub fn NavHeadingMenu(props: NavHeadingMenuProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let close_scope = use_context::<NavHeadingCloseScope>();
    let close_menu_with = {
        let close_scope = close_scope.clone();
        move |restore_focus: bool| {
            if let Some(scope) = &close_scope {
                (scope.close)(restore_focus);
            }
            if let Some(cb) = props.on_close.get_untracked() {
                spawn(async move {
                    let _ = cb.call(()).await;
                });
            }
        }
    };
    let close_menu: Rc<dyn Fn(bool)> = {
        let close_with = close_menu_with.clone();
        Rc::new(move |restore_focus: bool| close_with(restore_focus))
    };
    let close_escape: Rc<dyn Fn()> = {
        let close_with = close_menu_with.clone();
        Rc::new(move || close_with(true))
    };

    let focus = NavMenuFocus::new(close_scope.as_ref().map(|s| s.open));
    let root_owner = close_scope.as_ref().map(|s| s.owner);
    let mut menu_generation = None;
    if let Some(scope) = close_scope {
        let gen_id = scope.menu_generation.get_untracked().wrapping_add(1);
        scope.menu_generation.set(gen_id);
        menu_generation = Some((scope.menu_generation, gen_id));
        scope.menu_mounted.set(true);
        let menu_mounted = scope.menu_mounted;
        let menu_gen = scope.menu_generation;
        cleanup(move || {
            if untracked(|| menu_gen.try_get()) == Some(gen_id) {
                let _ = menu_mounted.try_set(false);
            }
        });
        let f = focus.clone();
        let want = scope.want_focus_first;
        let open = scope.open;
        effect(move || {
            let _ = f.changed.get();
            if open.get() && want.get() && f.focus_first() {
                want.set(false);
            }
        });
    }
    let root = element_ref();
    let on_enter = focus.clone();
    root.on_focus_in(move || on_enter.menu_focused.set(true));
    let on_leave = focus.clone();
    root.on_focus_out(move || on_leave.menu_focused.set(false));

    let key_focus = focus.clone();
    let key_close = close_escape.clone();
    effect(move || {
        if !key_focus.is_open()
            || (!key_focus.menu_focused.get() && key_focus.focused.get().is_none())
        {
            return;
        }
        for (key, delta) in [("down", 1_isize), ("up", -1_isize)] {
            let f = key_focus.clone();
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                    ..Default::default()
                },
                move |_| f.step(delta),
            );
        }
        {
            let f = key_focus.clone();
            on_key_with(
                "home",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| {
                    let _ = f.focus_first();
                },
            );
        }
        {
            let f = key_focus.clone();
            on_key_with(
                "end",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| f.focus_last(),
            );
        }
        {
            let close = key_close.clone();
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| close(),
            );
        }
        if key_focus.focused.get().is_some() || key_focus.current.get().is_some() {
            for key in ["enter", "space"] {
                let f = key_focus.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: false,
                        ..Default::default()
                    },
                    move |_| f.activate_focused(),
                );
            }
        }
        let f = key_focus.clone();
        on_key_char(
            KeyOptions {
                repeat: false,
                ..Default::default()
            },
            move |chars| {
                for ch in chars.chars() {
                    f.type_ahead(ch);
                }
            },
        );
    });

    provide_context(NavHeadingMenuScope {
        owner: root_owner,
        menu_generation,
        size: props.size,
        close: close_menu,
        focus: focus.clone(),
    });

    view()
        .element_ref(&root)
        .role(AccessibilityRole::Menu)
        .gap(px(2.0))
        .min_w(move || {
            props
                .min_width
                .get()
                .unwrap_or_else(|| props.size.get().default_min_width().into())
        })
        .child(props.children)
}

/// Props for NavHeadingMenuItem.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct NavHeadingMenuItemProps {
    /// Primary label text or content.
    pub label: Prop<NodeContent>,
    /// Optional leading icon.
    pub icon: Prop<Option<NodeContent>>,
    /// Optional secondary description beneath the label.
    pub description: Prop<Option<NodeContent>>,
    /// Optional navigation destination.
    pub href: Prop<Option<LinkDestination>>,
    /// Callback invoked when the item is activated.
    pub on_click: Prop<Option<ButtonClickHandler>>,
    /// When true, dims the item and blocks activation and navigation.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
}

/// Individual navigation action or link item inside a NavHeadingMenu.
#[component]
pub fn NavHeadingMenuItem(props: NavHeadingMenuItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let scope = use_context::<NavHeadingMenuScope>();
    let node = element_ref();
    let label_ref = element_ref();
    let measured_label = signal(None::<SharedString>);

    let sync_label = move || {
        if let NodeContent::Text(s) = props.label.get_untracked() {
            measured_label.set((!s.is_empty()).then_some(s));
            return;
        }
        spawn(async move {
            let text = label_ref.text_content().await;
            measured_label.set((!text.is_empty()).then(|| text.into()));
        });
    };
    after_answer(sync_label);

    let item_label = move || -> Option<SharedString> {
        match props.label.get() {
            NodeContent::Text(s) => (!s.is_empty()).then_some(s),
            _ => measured_label.get(),
        }
    };

    let dispatching = Rc::new(Cell::new(false));
    let item_mounted = Rc::new(Cell::new(true));
    {
        let item_mounted = item_mounted.clone();
        cleanup(move || item_mounted.set(false));
    }
    let activate: Rc<dyn Fn(PressEvent, bool)> = {
        let close_scope = scope.clone();
        let dispatching = dispatching.clone();
        let item_mounted = item_mounted.clone();
        Rc::new(move |press: PressEvent, from_keyboard: bool| {
            if props.is_disabled.get_untracked()
                || dispatching.get()
                || close_scope
                    .as_ref()
                    .is_some_and(|s| !s.focus.is_open_untracked())
            {
                return;
            }
            let restore_focus = from_keyboard
                || close_scope.as_ref().is_some_and(|s| {
                    s.focus.menu_focused.get_untracked()
                        || s.focus.focused.get_untracked().is_some()
                });
            let event = ButtonClickEvent::new(press);
            let handler = props.on_click.get_untracked();
            let had_handler = handler.is_some();
            let href = match props.href.get_untracked() {
                Some(LinkDestination::Path(path)) if super::valid_destination(&path) => Some(path),
                _ => None,
            };
            let close = close_scope.as_ref().map(|s| s.close.clone());
            let close_check = close_scope.clone();
            dispatching.set(true);
            let handled = handler.map(|h| event.dispatch_to(&h));
            if handled.is_none() {
                event.seal_action();
            }
            let dispatching = dispatching.clone();
            let item_mounted = item_mounted.clone();
            let root_owner = close_scope.as_ref().and_then(|s| s.owner);
            let finish = move || {
                spawn(async move {
                    let ok = match handled {
                        Some(fut) => fut.await.is_ok(),
                        None => true,
                    };
                    if had_handler {
                        next_frame().await;
                    }
                    dispatching.set(false);
                    if !ok {
                        return;
                    }
                    if event.default_prevented() {
                        return;
                    }
                    if close_check
                        .as_ref()
                        .is_some_and(|s| !s.focus.is_open_untracked())
                    {
                        return;
                    }
                    if let Some(path) = href
                        && nsh_core::open_url::check_url(&path).is_ok()
                    {
                        drop(open_url(path.to_string()));
                    }
                    if let Some(close) = close {
                        // Re-check focus after awaiting onClick: if the handler moved focus elsewhere
                        // while this item remained mounted (e.g. autoFocus input or ref.focus()), do
                        // not steal it back. If the handler replaced/unmounted the menu (e.g. reactive
                        // menu slot rebuild on heading change), preserve `restore_focus`.
                        let menu_replaced = close_check
                            .as_ref()
                            .and_then(|s| s.menu_generation)
                            .is_some_and(|(gen_ref, gen_id)| {
                                untracked(|| gen_ref.try_get()).is_some_and(|cur| cur != gen_id)
                            });
                        let should_restore = restore_focus
                            && (!had_handler
                                || !item_mounted.get()
                                || menu_replaced
                                || close_check.as_ref().is_some_and(|s| {
                                    untracked(|| s.focus.menu_focused.try_get()).unwrap_or(false)
                                        || untracked(|| s.focus.focused.try_get())
                                            .flatten()
                                            .is_some()
                                }));
                        close(should_restore);
                    }
                });
            };
            if let Some(owner) = root_owner {
                owner.run(finish);
            } else {
                finish();
            }
        })
    };

    if let Some(scope) = &scope {
        let key_activate = activate.clone();
        scope.focus.register(
            node,
            Rc::new(item_label),
            Rc::new(move || props.is_disabled.get()),
            Rc::new(move || key_activate(PressEvent::default(), true)),
        );
    }

    let tab_scope = scope.clone();
    let press_scope = scope.clone();
    let menu_size = scope.as_ref().map(|s| s.size);

    let href_path = move || -> Option<SharedString> {
        if props.is_disabled.get() {
            return None;
        }
        match props.href.get() {
            Some(LinkDestination::Path(path)) if super::valid_destination(&path) => Some(path),
            _ => None,
        }
    };

    theme::enable_icon_foreground_inheritance();
    let enabled = move || !props.is_disabled.get();
    interaction::transparent_interactive_chrome(
        view()
            .element_ref(&node)
            .role(AccessibilityRole::Menuitem)
            .optional_label(item_label)
            .disabled(props.is_disabled)
            .focusable(move || {
                if props.is_disabled.get()
                    || tab_scope.as_ref().is_some_and(|s| !s.focus.is_open())
                {
                    return false;
                }
                tab_scope
                    .as_ref()
                    .is_none_or(|s| s.focus.tab_stop() == Some(node))
            })
            .__link_href(href_path)
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(8.0))
            .w_full()
            .rounded(theme::radius_element)
            .py(move || menu_size.map(|s| s.get()).unwrap_or_default().item_padding().0)
            .px(move || menu_size.map(|s| s.get()).unwrap_or_default().item_padding().1)
            .text_color(theme::foreground)
            .style_with(move |s| {
                let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                if props.is_disabled.get() {
                    s.opacity(0.5)
                } else {
                    s
                }
            })
            .focus(|s| s.bg(theme::neutral))
            .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
            .on_press(move |press: &PressEvent| {
                if props.is_disabled.get_untracked()
                    || press_scope
                        .as_ref()
                        .is_some_and(|s| !s.focus.is_open_untracked())
                {
                    return;
                }
                if let Some(scope) = &press_scope
                    && scope.focus.focused.get_untracked() != Some(node)
                {
                    scope.focus.focus_node(node);
                }
                activate(*press, false);
            })
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    provide_context(super::icon::IconSlotSize(computed(|| crate::IconSize::Sm)));
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(move || {
                            if props.is_disabled.get() {
                                theme::text_disabled()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .child(super::icon::render_icon(&ic, host, "icon", px(16.0)))
                })
            }))
            .child(
                view()
                    .element_ref(&label_ref)
                    .flex_1()
                    .min_w(px(0.0))
                    .on_layout(move |_: &Bounds<Points>| sync_label())
                    .child(dynamic(move || match props.label.get() {
                        NodeContent::Text(s) => text(s)
                            .text_size(px(14.0))
                            .text_color(theme::foreground)
                            .truncate()
                            .into_element(),
                        other => other.render(host, "label"),
                    }))
                    .child(dynamic(move || {
                        props.description.get().map(|desc| match desc {
                            NodeContent::Text(s) => text(s)
                                .text_size(px(12.0))
                                .text_color(theme::secondary_foreground)
                                .truncate()
                                .into_element(),
                            other => other.render(host, "description"),
                        })
                    })),
            ),
        enabled,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::platform::{Idiom, Os};
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    #[test]
    fn nav_heading_menu_ignores_keys_and_focus_when_close_scope_closed() -> Result<(), String> {
        #[component]
        fn ExitHoldMenuScene() -> impl IntoElement {
            let open = signal(true);
            let want_focus_first = signal(true);
            let menu_mounted = signal(false);
            let count = signal(0_u32);
            let last = signal("none");
            let focused = signal("none");
            let before_ref = element_ref();
            let close: Rc<dyn Fn(bool)> = Rc::new(move |_| {
                open.set(false);
            });

            on_key_with(
                "x",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| open.set(false),
            );
            on_key_with(
                "b",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| before_ref.focus(),
            );

            let on_first = ButtonClickHandler::new(move |_| {
                count.update(|n| *n += 1);
                last.set("First");
            });
            let on_second = ButtonClickHandler::new(move |_| {
                count.update(|n| *n += 1);
                last.set("Second");
            });

            provide_context(NavHeadingCloseScope {
                owner: Owner::current(),
                open,
                close,
                want_focus_first,
                menu_mounted,
                menu_generation: signal(0u64),
            });

            view()
                .w_full()
                .h_full()
                .gap(px(8.))
                .child(
                    view()
                        .element_ref(&before_ref)
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .label("Before")
                        .on_focus(move || focused.set("Before"))
                        .child(text("Before")),
                )
                .child(
                    nav_heading_menu()
                        .child(
                            nav_heading_menu_item()
                                .label(NodeContent::Text("First".into()))
                                .on_click(Some(on_first)),
                        )
                        .child(
                            nav_heading_menu_item()
                                .label(NodeContent::Text("Second".into()))
                                .on_click(Some(on_second)),
                        ),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .label("After")
                        .on_focus(move || focused.set("After"))
                        .on_press(move || {
                            last.set("After");
                        })
                        .child(text("After")),
                )
                .child(text(move || {
                    format!(
                        "Open={} Count={} Last={} Focused={}",
                        open.get(),
                        count.get(),
                        last.get(),
                        focused.get()
                    )
                }))
        }

        let mut config = EngineConfig::new(windowed_root::<ExitHoldMenuScene>());
        config.environment.os = Os::MacOs;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;

        app.wait_for("Open=true Count=0 Last=none Focused=none")?;
        app.wait_for("role:menuitem[First]")?;

        // Simulate Web 125ms exit hold: flip close scope open=false while menu stays mounted
        // and focus is still inside the menu.
        app.press_key("x")?;
        app.wait_for("Open=false Count=0 Last=none Focused=none")?;

        // Keys during exit hold must NOT navigate or activate any item.
        app.press_key("down")?;
        app.press_key("enter")?;
        app.press_key("enter")?;
        app.press_key("space")?;
        app.wait(Duration::from_millis(40))?;
        assert!(
            app.screen().shows("Open=false Count=0 Last=none Focused=none"),
            "Closed exit-held NavHeadingMenu must ignore ArrowDown/Enter/Space, got: {:?}",
            app.screen().texts()
        );

        // Direct press on items during exit hold must also be ignored.
        app.press("role:menuitem[First]")?;
        app.press("role:menuitem[Second]")?;
        app.wait(Duration::from_millis(40))?;
        assert!(
            app.screen().shows("Open=false Count=0 Last=none Focused=none"),
            "Closed exit-held NavHeadingMenu must ignore presses, got: {:?}",
            app.screen().texts()
        );

        // Items must no longer be focusable: Tab from Before jumps straight to After.
        app.press_key("b")?;
        app.wait_for("Open=false Count=0 Last=none Focused=Before")?;
        app.press_key("tab")?;
        app.press_key("enter")?;
        app.wait_for("Open=false Count=0 Last=After Focused=After")?;
        Ok(())
    }
}
