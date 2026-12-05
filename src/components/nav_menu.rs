//! Accessible menu container and items for navigation heading popovers.
use super::{
    callback::CallbackProp,
    link_destination::LinkDestination,
    node_content::NodeContent,
};
use crate::{ButtonClickEvent, ButtonClickHandler, theme};
use nsh_core::{
    RevealOptions, ScrollAlignment,
    element::{KeyOptions, OrderWatch, open_url, watch_order},
    keymap::When,
    prelude::*,
    time::{Instant, now},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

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

/// Close callback provided by TopNavHeading / SideNavHeading popovers.
#[derive(Clone)]
pub(crate) struct NavHeadingCloseScope {
    pub close: Rc<dyn Fn()>,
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
    items: Rc<RefCell<Vec<NavMenuItemEntry>>>,
    order: OrderWatch,
    changed: Signal<u64>,
    current: Signal<Option<ElementRef>>,
    focused: Signal<Option<ElementRef>>,
    menu_focused: Signal<bool>,
    typing: Rc<RefCell<(String, Option<Instant>)>>,
}

impl NavMenuFocus {
    fn new() -> Self {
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
            items,
            order,
            changed,
            current,
            focused,
            menu_focused,
            typing: Rc::new(RefCell::new((String::new(), None))),
        }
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
        after_answer(move || {
            if untracked(|| current.try_get()) == Some(Some(node)) {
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

    fn focus_first(&self) {
        if let Some(first) = self.enabled().first() {
            self.focus_node(first.node);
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
    pub size: Prop<NavHeadingMenuSize>,
    pub close: Rc<dyn Fn()>,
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
    let close_menu: Rc<dyn Fn()> = Rc::new(move || {
        if let Some(scope) = &close_scope {
            (scope.close)();
        }
        if let Some(cb) = props.on_close.get_untracked() {
            spawn(async move {
                let _ = cb.call(()).await;
            });
        }
    });

    let focus = NavMenuFocus::new();
    let root = element_ref();
    let on_enter = focus.clone();
    root.on_focus_in(move || on_enter.menu_focused.set(true));
    let on_leave = focus.clone();
    root.on_focus_out(move || on_leave.menu_focused.set(false));

    let key_focus = focus.clone();
    let key_close = close_menu.clone();
    effect(move || {
        if !key_focus.menu_focused.get() && key_focus.focused.get().is_none() {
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
                move |_| f.focus_first(),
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
        for key in [
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7",
            "8", "9",
        ] {
            let f = key_focus.clone();
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |k| {
                    if let Some(ch) = k.chars().next() {
                        f.type_ahead(ch);
                    }
                },
            );
        }
    });

    provide_context(NavHeadingMenuScope {
        size: props.size,
        close: close_menu,
        focus: focus.clone(),
    });

    let typing_focus = focus;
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
        .on_key_down(move |event: &KeyEvent| {
            if event.repeat
                || event.modifiers.cmd
                || ((event.modifiers.ctrl || event.modifiers.alt) && !event.modifiers.alt_graph)
            {
                return;
            }
            let mut chars = event.key.chars();
            if let Some(ch) = chars.next()
                && chars.next().is_none()
                && ch != ' '
                && !ch.is_control()
                && (!ch.is_ascii_alphanumeric() || event.modifiers.shift || event.modifiers.alt_graph)
            {
                typing_focus.type_ahead(ch);
            }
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

    let activate: Rc<dyn Fn(PressEvent)> = {
        let close_scope = scope.clone();
        Rc::new(move |press: PressEvent| {
            if props.is_disabled.get_untracked() {
                return;
            }
            let event = ButtonClickEvent::new(press);
            let handler = props.on_click.get_untracked();
            let href = match props.href.get_untracked() {
                Some(LinkDestination::Path(path)) if super::valid_destination(&path) => Some(path),
                _ => None,
            };
            let close = close_scope.as_ref().map(|s| s.close.clone());
            let handled = handler.map(|h| event.dispatch_to(&h));
            if handled.is_none() {
                event.seal_action();
            }
            spawn(async move {
                if let Some(fut) = handled
                    && fut.await.is_err()
                {
                    return;
                }
                if event.default_prevented() {
                    return;
                }
                if let Some(path) = href
                    && nsh_core::open_url::check_url(&path).is_ok()
                {
                    drop(open_url(path.to_string()));
                }
                if let Some(close) = close {
                    close();
                }
            });
        })
    };

    if let Some(scope) = &scope {
        let key_activate = activate.clone();
        scope.focus.register(
            node,
            Rc::new(item_label),
            Rc::new(move || props.is_disabled.get()),
            Rc::new(move || key_activate(PressEvent::default())),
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

    view()
        .element_ref(&node)
        .role(AccessibilityRole::Menuitem)
        .optional_label(item_label)
        .disabled(props.is_disabled)
        .focusable(move || {
            if props.is_disabled.get() {
                return false;
            }
            tab_scope
                .as_ref()
                .is_none_or(|s| s.focus.tab_stop() == Some(node))
        })
        .__link_href(href_path)
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .rounded(px(6.0))
        .py(move || menu_size.map(|s| s.get()).unwrap_or_default().item_padding().0)
        .px(move || menu_size.map(|s| s.get()).unwrap_or_default().item_padding().1)
        .text_color(theme::foreground)
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .style_when(move || !props.is_disabled.get(), |s| s.cursor_pointer())
        .hover(|s| s.bg(theme::neutral))
        .focus(|s| s.bg(theme::neutral))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(theme::focus)
        })
        .on_press(move |press: &PressEvent| {
            if props.is_disabled.get_untracked() {
                return;
            }
            if let Some(scope) = &press_scope {
                scope.focus.focus_node(node);
            }
            activate(*press);
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| super::icon::render_icon(&ic, host, "icon", px(16.0)))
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
        )
}
