use super::{
    chat::slot,
    checkbox_list::wrap_group_field,
    collection_focus::bind,
    field::{field_props, local, tip},
    indicator::{IndicatorSize, SingleSelectionIndicatorState, radio_indicator_interactive},
    interaction,
};
use crate::{CheckboxSize, ListItemAlign, NodeContent, theme};
use nsh_core::{
    AccessibilityState, Checked, KeyCapture, KeyEvent, LineHeight,
    element::{OrderWatch, layout_rtl, watch_order},
    geometry::Axis,
    keymap::Keystroke,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

field_props!(RadioListProps {
    pub value: Prop<SharedString>,
    #[prop(default = Axis::Vertical)] pub orientation: Prop<Axis>,
    #[prop(default)] pub size: Prop<CheckboxSize>,
    /// Allow clicking/tapping or pressing Space on the already-checked radio to clear the group.
    #[prop(default)] pub is_clearable: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub html_name: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
});

#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioListEvent {
    #[args(event)]
    Change(SharedString),
}

#[derive(Clone)]
struct RadioItemEntry {
    key: u64,
    node: ElementRef,
    value: Prop<SharedString>,
    checked: Memo<bool>,
    disabled: Memo<bool>,
}

#[derive(Clone)]
struct RadioSet {
    current: Prop<SharedString>,
    disabled: Prop<bool>,
    clearable: Prop<bool>,
    size: Prop<CheckboxSize>,
    disabled_message: Prop<Option<SharedString>>,
    items: Rc<RefCell<Vec<RadioItemEntry>>>,
    next_key: Rc<Cell<u64>>,
    changed: Signal<u64>,
    focused: Signal<Option<u64>>,
    tab_stop: Memo<Option<u64>>,
    order: OrderWatch,
    cx: Scope<RadioListEvent>,
}

impl RadioSet {
    fn register(
        &self,
        node: ElementRef,
        value: Prop<SharedString>,
        checked: Memo<bool>,
        disabled: Memo<bool>,
    ) -> u64 {
        let key = self.next_key.get();
        self.next_key.set(key + 1);
        self.items.borrow_mut().push(RadioItemEntry {
            key,
            node,
            value,
            checked,
            disabled,
        });
        self.changed.update(|n| *n += 1);
        self.order.invalidate();
        let items = self.items.clone();
        let focused = self.focused;
        let changed = self.changed;
        let order = self.order.clone();
        cleanup(move || {
            items.borrow_mut().retain(|i| i.key != key);
            if focused.try_get() == Some(Some(key)) {
                focused.try_set(None);
            }
            if let Some(n) = changed.try_get() {
                changed.try_set(n + 1);
                order.invalidate();
            }
        });
        key
    }

    fn step(&self, dir: &str) {
        if self.disabled.get_untracked() {
            return;
        }
        let target = {
            let items = self.items.borrow();
            let enabled: Vec<usize> = (0..items.len())
                .filter(|&i| !items[i].disabled.get_untracked())
                .collect();
            let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
                return;
            };
            let from = self
                .focused
                .get_untracked()
                .and_then(|key| enabled.iter().position(|&i| items[i].key == key));
            let to = match (dir, from) {
                ("home", _) => first,
                ("end", _) => last,
                ("next", None) => first,
                ("prev", None) => last,
                ("next", Some(at)) => enabled[(at + 1) % enabled.len()],
                ("prev", Some(at)) => enabled[(at + enabled.len() - 1) % enabled.len()],
                _ => return,
            };
            let item = &items[to];
            (item.key, item.node, item.value.get_untracked())
        };
        let (key, node, val) = target;
        self.focused.set(Some(key));
        node.focus();
        if self.current.get_untracked() != val {
            self.cx.emit(RadioListEvent::Change(val));
        }
    }
}

#[component]
pub fn RadioList(props: RadioListProps, cx: Scope<RadioListEvent>) -> impl IntoElement {
    let field = props.field();
    let items: Rc<RefCell<Vec<RadioItemEntry>>> = Rc::new(RefCell::new(Vec::new()));
    let changed = signal(0_u64);
    let focused = signal(None::<u64>);
    let (read_order, write_order) = (items.clone(), items.clone());
    let order = watch_order(
        move || read_order.borrow().iter().map(|i| i.node).collect(),
        move |indices| {
            let prev = write_order.borrow().clone();
            *write_order.borrow_mut() = indices
                .iter()
                .filter_map(|&idx| prev.get(idx).cloned())
                .collect();
            changed.update(|n| *n += 1);
        },
    );
    let read_stop = items.clone();
    let tab_stop = computed(move || {
        changed.get();
        let all = read_stop.borrow();
        let enabled = |entry: &RadioItemEntry| !entry.disabled.try_get().unwrap_or(true);
        let checked = |entry: &RadioItemEntry| entry.checked.try_get().unwrap_or(false);
        if let Some(f) = focused.get()
            && all.iter().any(|i| i.key == f && enabled(i))
        {
            return Some(f);
        }
        if let Some(item) = all.iter().find(|i| checked(i) && enabled(i)) {
            return Some(item.key);
        }
        if let Some(item) = all.iter().find(|i| enabled(i)) {
            return Some(item.key);
        }
        // Keep one focusable Tab stop when the whole RadioList is disabled so disabledMessage
        // remains discoverable by keyboard.
        all.iter()
            .find(|i| checked(i))
            .or_else(|| all.first())
            .map(|i| i.key)
    });

    let set = RadioSet {
        current: props.value,
        disabled: props.is_disabled,
        clearable: props.is_clearable,
        size: props.size,
        disabled_message: props.disabled_message,
        items,
        next_key: Rc::new(Cell::new(1)),
        changed,
        focused,
        tab_stop,
        order,
        cx,
    };

    let nav = set.clone();
    effect(move || {
        if nav.focused.get().is_none() || props.is_disabled.get() {
            return;
        }
        // WAI-ARIA radiogroup: both Left/Right (RTL-aware) and Up/Down navigate between radios.
        let (left_dir, right_dir) = if layout_rtl() {
            ("next", "prev")
        } else {
            ("prev", "next")
        };
        let keys: [(&str, &str); 6] = [
            ("left", left_dir),
            ("right", right_dir),
            ("up", "prev"),
            ("down", "next"),
            ("home", "home"),
            ("end", "end"),
        ];
        for (key, dir) in keys {
            let nav = nav.clone();
            bind(key, move || nav.step(dir));
        }
    });

    provide_context(set);

    let group_description = move || {
        let mut parts = Vec::new();
        if let Some(base) = field.description(None, false) {
            parts.push(base.to_string());
        }
        if props.is_required.get() && !props.is_optional.get() {
            let req = local("Required", "必填");
            if !parts.iter().any(|p| p.contains(req)) {
                parts.push(req.to_owned());
            }
        }
        let base = if parts.is_empty() {
            None
        } else {
            Some(SharedString::from(parts.join(". ")))
        };
        interaction::disabled_accessibility_description(
            props.is_disabled.get(),
            props.disabled_message.get(),
            base,
        )
    };

    let group = view()
        .role(AccessibilityRole::Radiogroup)
        .label(move || field.name())
        .optional_accessibility_description(group_description)
        .accessibility_orientation(move || Some(props.orientation.get()))
        .accessibility_state(move || AccessibilityState {
            invalid: field.invalid(),
            ..AccessibilityState::default()
        })
        .style_with(move |s| {
            if props.orientation.get() == Axis::Horizontal {
                s.flex_row().flex_wrap().gap(px(20.))
            } else {
                s.flex_col().gap(px(8.))
            }
        })
        .tooltip(tip(move || {
            props
                .disabled_message
                .get()
                .filter(|_| props.is_disabled.get())
                .unwrap_or_default()
        }))
        .child(props.children);

    wrap_group_field(field, group, cx.__host())
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RadioListItemProps {
    pub label: Prop<NodeContent>,
    pub value: Prop<SharedString>,
    pub description: Prop<Option<NodeContent>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub accessibility_label: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub align: Prop<ListItemAlign>,
}

#[component]
pub fn RadioListItem(props: RadioListItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let group = use_context::<RadioSet>().expect("RadioListItem requires a RadioList");
    let checked = computed(move || group.current.get() == props.value.get());
    let disabled = computed(move || props.is_disabled.get() || group.disabled.get());
    let node = element_ref();
    let key = group.register(node, props.value, checked, disabled);
    let is_stop = move || group.tab_stop.get() == Some(key);

    let hovered = signal(false);
    let pressed = signal(false);
    let focused = signal(false);

    let name = move || {
        props
            .accessibility_label
            .get()
            .or_else(|| super::text::scalar_text(&props.label.get()).map(Into::into))
            .or_else(|| {
                let plain = props.label.get().plain_text();
                (!plain.is_empty()).then(|| SharedString::from(plain))
            })
    };
    let description_text = move || {
        props
            .description
            .get()
            .map(|n| n.plain_text())
            .filter(|s| !s.is_empty())
            .map(SharedString::from)
    };
    let item_a11y_description = move || {
        let group_msg = group.disabled_message.get().filter(|_| group.disabled.get());
        interaction::disabled_accessibility_description(
            disabled.get(),
            group_msg,
            description_text(),
        )
    };

    let mark = radio_indicator_interactive(
        cx.__host(),
        move || {
            if checked.get() {
                SingleSelectionIndicatorState::Checked
            } else {
                SingleSelectionIndicatorState::Unchecked
            }
        },
        move || match group.size.get() {
            CheckboxSize::Sm => IndicatorSize::Sm,
            CheckboxSize::Md => IndicatorSize::Md,
        },
        move || disabled.get(),
        move || hovered.get(),
        move || pressed.get(),
        focused,
        false,
    );

    let label = view()
        .min_w(px(0.))
        .flex_1()
        .child(
            view()
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)))
                .font_weight(FontWeight::NORMAL)
                .text_color(theme::foreground)
                .child(dynamic(move || {
                    props.label.get().render(cx.__host(), "label")
                })),
        )
        .child(when(
            move || {
                props
                    .description
                    .get()
                    .is_some_and(|n| !matches!(n, NodeContent::Empty | NodeContent::Bool(_)))
            },
            move || {
                view()
                    .accessibility_elements_hidden(true)
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.)))
                    .text_color(theme::secondary_foreground)
                    .child(slot(props.description, cx.__host(), "description"))
            },
        ));

    let select_cx = group.cx;
    let activate = move |allow_clear: bool| {
        if disabled.get_untracked() {
            return;
        }
        if checked.get_untracked() {
            if allow_clear && group.clearable.get_untracked() {
                select_cx.emit(RadioListEvent::Change(SharedString::default()));
            }
        } else {
            select_cx.emit(RadioListEvent::Change(props.value.get_untracked()));
        }
    };
    let focused_sig = group.focused;
    let enabled_keys = || {
        KeyCapture::keys(
            ["space", "shift+space", "enter", "shift+enter"]
                .map(|k| Keystroke::parse_with(k, false).expect("valid radio key")),
        )
    };

    let is_focus_stop = move || {
        if props.is_disabled.get() && !group.disabled.get() {
            true
        } else {
            is_stop()
        }
    };

    let row = view()
        .element_ref(&node)
        .role(AccessibilityRole::Radio)
        .optional_label(name)
        .optional_accessibility_description(item_a11y_description)
        .accessibility_state(move || {
            let on = checked.get();
            AccessibilityState {
                checked: Some(if on { Checked::True } else { Checked::False }),
                selected: on,
                ..AccessibilityState::default()
            }
        })
        .focusable(is_focus_stop)
        .project_data("disabled", move || disabled.get())
        .capture_keys(move || {
            if disabled.get() {
                interaction::disabled_activation_key_capture()
            } else {
                enabled_keys()
            }
        });
    let row = interaction::interactive_cursor(row, move || !disabled.get());
    let row = interaction::guarded_press(row, move || disabled.get(), move |_| {
        node.focus();
        activate(true);
    });
    let row = interaction::guarded_key_down(row, move || disabled.get(), move |ev: &KeyEvent| {
        if ev.key == " " {
            if !ev.repeat {
                activate(true);
            }
        } else if interaction::is_activation_key(ev.key.as_ref()) {
            activate(false);
        }
    });

    row.text_color(theme::foreground)
        .flex_row()
        .gap(px(8.))
        .items_center()
        .style_with(move |s| match props.align.get() {
            ListItemAlign::Center => s.items_center(),
            ListItemAlign::Start => s.items_start(),
            ListItemAlign::FirstLine => s.items_baseline(),
        })
        .style_when(move || disabled.get(), |s| s.opacity(0.5))
        .on_mouse_enter(move |_: &nsh_core::MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_press_down(move || {
            if !disabled.get_untracked() {
                pressed.set(true);
            }
        })
        .on_press_up(move || pressed.set(false))
        .on_focus(move || {
            focused.set(true);
            focused_sig.set(Some(key));
        })
        .on_blur(move || {
            focused.set(false);
            pressed.set(false);
            if focused_sig.try_get() == Some(Some(key)) {
                focused_sig.try_set(None);
            }
        })
        .child(mark)
        .child(slot(props.start_content, cx.__host(), "startContent"))
        .child(label)
        .child(slot(props.end_content, cx.__host(), "endContent"))
}
