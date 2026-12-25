use super::{
    collection_focus::bind,
    field::{local, tip},
    interaction::{self, FocusRingTone},
    node_content::NodeContent,
};
use crate::{ButtonSize, TabListLayout, theme};
use nsh_core::{
    AccessibilityState, Checked, KeyCapture, KeyEvent, LineHeight,
    element::{OrderWatch, layout_rtl, watch_order},
    keymap::Keystroke,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// Selected item value, owned by the caller.
    pub value: Prop<SharedString>,
    /// Accessible name of the group.
    pub label: Prop<SharedString>,
    pub size: Prop<Option<ButtonSize>>,
    #[prop(default)]
    pub layout: Prop<TabListLayout>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    #[args(event)]
    Change(SharedString),
}

#[derive(Clone)]
struct SegmentEntry {
    key: u64,
    node: ElementRef,
    value: Prop<SharedString>,
    selected: Memo<bool>,
    own_disabled: Memo<bool>,
    disabled: Memo<bool>,
}

#[derive(Clone)]
struct Segments {
    props: SegmentedControlProps,
    size: Memo<ButtonSize>,
    cx: Scope<SegmentedControlEvent>,
    items: Rc<RefCell<Vec<SegmentEntry>>>,
    next_key: Rc<Cell<u64>>,
    changed: Signal<u64>,
    focused: Signal<Option<u64>>,
    tab_stop: Memo<Option<u64>>,
    order: OrderWatch,
    rects: Signal<HashMap<u64, Bounds<Points>>>,
}

impl Segments {
    fn register(
        &self,
        node: ElementRef,
        value: Prop<SharedString>,
        selected: Memo<bool>,
        own_disabled: Memo<bool>,
        disabled: Memo<bool>,
    ) -> u64 {
        let key = self.next_key.get();
        self.next_key.set(key + 1);
        self.items.borrow_mut().push(SegmentEntry {
            key,
            node,
            value,
            selected,
            own_disabled,
            disabled,
        });
        self.changed.update(|n| *n += 1);
        self.order.invalidate();
        let items = self.items.clone();
        let focused = self.focused;
        let changed = self.changed;
        let order = self.order.clone();
        let rects = self.rects;
        cleanup(move || {
            items.borrow_mut().retain(|i| i.key != key);
            if let Some(mut map) = rects.try_get() {
                if map.remove(&key).is_some() {
                    rects.try_set(map);
                }
            }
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

    fn record_bounds(&self, key: u64, bounds: Bounds<Points>) {
        if bounds.size.width.0 <= 0.0 || bounds.size.height.0 <= 0.0 {
            return;
        }
        let changed = self
            .rects
            .with_untracked(|map| map.get(&key).copied() != Some(bounds));
        if changed {
            self.rects.update(|map| {
                map.insert(key, bounds);
            });
        }
    }

    fn selected_bounds(&self) -> Option<Bounds<Points>> {
        self.changed.get();
        let selected_key = self
            .items
            .borrow()
            .iter()
            .find(|item| item.selected.try_get().unwrap_or(false))
            .map(|item| item.key)?;
        self.rects.with(|map| map.get(&selected_key).copied())
    }

    fn step(&self, dir: &str) {
        if self.props.is_disabled.get_untracked() {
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
        if self.props.value.get_untracked() != val {
            self.cx.emit(SegmentedControlEvent::Change(val));
        }
    }
}

/// A single-choice row of connected segments.
#[component]
pub fn SegmentedControl(
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
) -> impl IntoElement {
    let items: Rc<RefCell<Vec<SegmentEntry>>> = Rc::new(RefCell::new(Vec::new()));
    let changed = signal(0_u64);
    let focused = signal(None::<u64>);
    let rects: Signal<HashMap<u64, Bounds<Points>>> = signal(HashMap::new());
    let inherited_size = use_context::<super::action_group::ElementSizeContext>();
    let resolved_size = computed(move || {
        props
            .size
            .get()
            .or_else(|| {
                inherited_size.map(|ctx| match ctx.0.get() {
                    crate::FieldSize::Sm => ButtonSize::Sm,
                    crate::FieldSize::Md => ButtonSize::Md,
                    crate::FieldSize::Lg => ButtonSize::Lg,
                })
            })
            .unwrap_or_default()
    });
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

    // Matches upstream `orderTabStop`: focused enabled item -> selected segment (even if disabled)
    // -> first segment not disabled on its own -> first segment.
    let read_stop = items.clone();
    let tab_stop = computed(move || {
        changed.get();
        let all = read_stop.borrow();
        let enabled = |e: &SegmentEntry| !e.disabled.try_get().unwrap_or(true);
        let selected = |e: &SegmentEntry| e.selected.try_get().unwrap_or(false);
        let own_enabled = |e: &SegmentEntry| !e.own_disabled.try_get().unwrap_or(true);
        if let Some(f) = focused.get()
            && all.iter().any(|i| i.key == f && enabled(i))
        {
            return Some(f);
        }
        if let Some(item) = all.iter().find(|i| selected(i)) {
            return Some(item.key);
        }
        if let Some(item) = all.iter().find(|i| own_enabled(i)) {
            return Some(item.key);
        }
        all.first().map(|i| i.key)
    });

    let segments = Segments {
        props,
        size: resolved_size,
        cx,
        items,
        next_key: Rc::new(Cell::new(1)),
        changed,
        focused,
        tab_stop,
        order,
        rects,
    };

    let parent_toolbar = use_context::<super::action_group::ActionGroup>()
        .filter(|group| group.reaches_disabled);
    let parent_toolbar_for_hint = parent_toolbar.clone();
    let nav = segments.clone();
    effect(move || {
        if nav.focused.get().is_none() || props.is_disabled.get() {
            return;
        }
        let in_vertical_toolbar = parent_toolbar
            .as_ref()
            .is_some_and(|group| group.axis.get() == nsh_core::geometry::Axis::Vertical);
        let mut keys: Vec<(&str, &str)> = if layout_rtl() {
            vec![
                ("right", "prev"),
                ("left", "next"),
                ("home", "home"),
                ("end", "end"),
            ]
        } else {
            vec![
                ("left", "prev"),
                ("right", "next"),
                ("home", "home"),
                ("end", "end"),
            ]
        };
        if !in_vertical_toolbar {
            keys.push(("up", "prev"));
            keys.push(("down", "next"));
        }
        for (key, dir) in keys {
            let nav = nav.clone();
            bind(key, move || nav.step(dir));
        }
    });

    let lens_check = segments.clone();
    let lens_segments = segments.clone();
    provide_context(segments);

    let group_description = move || {
        interaction::disabled_accessibility_description(
            props.is_disabled.get(),
            props.disabled_message.get(),
            None,
        )
    };

    view()
        .role(AccessibilityRole::Radiogroup)
        .label(props.label)
        .optional_accessibility_description(group_description)
        .relative()
        .flex_row()
        .items_stretch()
        .p(px(4.))
        .gap(px(2.))
        .max_w(relative(1.))
        .rounded(theme::radius_element)
        .bg(theme::neutral)
        .style_when(move || props.is_disabled.get(), |s| s.opacity(0.5))
        .app_class(move || {
            Some(
                if props.layout.get() == TabListLayout::Fill {
                    "h-fit"
                } else {
                    "w-fit h-fit"
                }
                .into(),
            )
        })
        .style_when(
            move || props.layout.get() == TabListLayout::Fill,
            |s| s.w_full(),
        )
        .tooltip(tip(move || {
            props
                .disabled_message
                .get()
                .filter(|_| props.is_disabled.get())
                .unwrap_or_default()
        }))
        .child(when(
            move || lens_check.selected_bounds().is_some(),
            move || {
                let lens = lens_segments.clone();
                view()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .rounded(px(6.))
                    .bg(theme::surface)
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .style_with(move |s| {
                        let s = theme::transition_surface(s, theme::MotionSpec::FAST);
                        if let Some(b) = lens.selected_bounds() {
                            s.w(b.size.width)
                                .h(b.size.height)
                                .translate_x(b.origin.x)
                                .translate_y(b.origin.y)
                        } else {
                            s.opacity(0.)
                        }
                    })
            },
        ))
        .child(props.children)
        .child(when(
            move || !props.is_disabled.get() && parent_toolbar_for_hint.is_none(),
            || {
                crate::visually_hidden(|| {
                    local(
                        "Use Left, Right, Up, and Down arrow keys to navigate",
                        "使用上下左右方向键导航",
                    )
                })
            },
        ))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlItemProps {
    pub value: Prop<SharedString>,
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    pub icon: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
}

/// One radio option in a SegmentedControl.
#[component]
pub fn SegmentedControlItem(
    props: SegmentedControlItemProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let segments = use_context::<Segments>()
        .expect("SegmentedControlItem requires a SegmentedControl");
    let group = segments.props;
    let owner = segments.cx;
    let selected = computed(move || group.value.get() == props.value.get());
    let own_disabled = computed(move || props.is_disabled.get());
    let disabled = computed(move || group.is_disabled.get() || own_disabled.get());
    let node = element_ref();
    let key = segments.register(node, props.value, selected, own_disabled, disabled);
    let is_stop = move || segments.tab_stop.get() == Some(key);

    let group_size = segments.size;
    provide_context(super::icon::IconSlotSize(computed(
        move || match group_size.get() {
            ButtonSize::Sm | ButtonSize::Md => crate::IconSize::Sm,
            ButtonSize::Lg => crate::IconSize::Md,
        },
    )));
    theme::bind_surface_foreground_boundary(move || !selected.get());

    let icon_points = move || {
        px(match group_size.get() {
            ButtonSize::Sm => 14.,
            ButtonSize::Md => 16.,
            ButtonSize::Lg => 18.,
        })
    };

    let item_tip = move || {
        if group.is_disabled.get() {
            group.disabled_message.get().unwrap_or_default()
        } else if props.is_label_hidden.get() {
            props.label.get()
        } else {
            SharedString::default()
        }
    };
    let item_description = move || {
        interaction::disabled_accessibility_description(
            disabled.get(),
            group.disabled_message.get().filter(|_| group.is_disabled.get()),
            None,
        )
    };

    let hovered = signal(false);
    let pressed = signal(false);
    let focused_sig = segments.focused;
    let bounds_segments = segments.clone();
    let lens_ready_segments = segments.clone();

    let activate = move || {
        if !disabled.get_untracked() && !selected.get_untracked() {
            owner.emit(SegmentedControlEvent::Change(props.value.get_untracked()));
        }
    };

    let enabled_keys = || {
        KeyCapture::keys(
            ["space", "shift+space", "enter", "shift+enter"]
                .map(|k| Keystroke::parse_with(k, false).expect("valid segment key")),
        )
    };

    let contents = view()
        .items_center()
        .justify_center()
        .min_w(px(0.))
        .flex_row()
        .gap(px(4.))
        .child(when(
            move || props.icon.get().is_some(),
            move || {
                NodeContent::place(props.icon, cx.__host(), "icon", move |slot| {
                    slot.size(icon_points)
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                })
            },
        ))
        .child(when(
            move || !props.is_label_hidden.get(),
            move || text(props.label).min_w(px(0.)).truncate(),
        ));

    let item = view()
        .element_ref(&node)
        .role(AccessibilityRole::Radio)
        .label(props.label)
        .optional_accessibility_description(item_description)
        .accessibility_state(move || {
            let on = selected.get();
            AccessibilityState {
                checked: Some(if on { Checked::True } else { Checked::False }),
                selected: on,
                ..AccessibilityState::default()
            }
        })
        .focusable(is_stop)
        .project_data("disabled", move || disabled.get())
        .capture_keys(move || {
            if disabled.get() {
                interaction::disabled_activation_key_capture()
            } else {
                enabled_keys()
            }
        });
    let item = interaction::interactive_cursor(item, move || !disabled.get());
    let item = interaction::guarded_press(item, move || disabled.get(), move |_| {
        node.focus();
        activate();
    });
    let item = interaction::guarded_key_down(item, move || disabled.get(), move |ev: &KeyEvent| {
        if interaction::is_activation_key(ev.key.as_ref()) {
            activate();
        }
    });

    item.relative()
        .on_layout(move |bounds: &Bounds<Points>| {
            bounds_segments.record_bounds(key, *bounds);
        })
        .style_with(move |s| {
            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
            let s = if selected.get() {
                let s = s.text_color(theme::foreground()).font_weight(FontWeight::SEMIBOLD);
                if lens_ready_segments.selected_bounds().is_none() {
                    s.bg(theme::surface())
                } else {
                    s.bg(AdaptiveColor::TRANSPARENT)
                }
            } else {
                let s = if disabled.get() {
                    s.text_color(theme::text_disabled())
                } else if !theme::inherits_surface_foreground() {
                    s.text_color(theme::secondary_foreground_elevated())
                } else {
                    s
                };
                let bg = if disabled.get() {
                    AdaptiveColor::TRANSPARENT
                } else if pressed.get() {
                    theme::button_pressed(interaction::transparent_fill())
                } else if hovered.get() {
                    theme::button_hover(interaction::transparent_fill())
                } else {
                    AdaptiveColor::TRANSPARENT
                };
                s.font_weight(FontWeight::NORMAL).bg(bg)
            };
            match group_size.get() {
                ButtonSize::Sm => s
                    .h(px(20.))
                    .px(px(8.))
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(20.))),
                ButtonSize::Md => s
                    .h(px(24.))
                    .px(px(12.))
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.))),
                ButtonSize::Lg => s
                    .h(px(28.))
                    .px(px(12.))
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.))),
            }
        })
        .style_when(
            move || group.layout.get() == TabListLayout::Fill,
            |s| s.flex_1(),
        )
        .style_when(move || props.is_label_hidden.get(), |s| s.flex_shrink_0())
        .min_w(px(0.))
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .style_when(
            move || props.is_disabled.get() && !group.is_disabled.get(),
            |s| s.opacity(0.5),
        )
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .on_mouse_enter(move |_: &nsh_core::MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_press_down(move || {
            if !disabled.get_untracked() && !selected.get_untracked() {
                pressed.set(true);
            }
        })
        .on_press_up(move || pressed.set(false))
        .on_focus(move || focused_sig.set(Some(key)))
        .on_blur(move || {
            pressed.set(false);
            if focused_sig.try_get() == Some(Some(key)) {
                focused_sig.try_set(None);
            }
        })
        .tooltip(tip(item_tip))
        .child(contents)
}
