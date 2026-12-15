use super::{
    field::{effective_rtl, inline_row, local},
    interaction,
};
use crate::{CallbackProp, OutlineItem, theme};
mod viewport;
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, KeyCapture, KeyEvent, LineHeight, RevealOptions,
    WebElement,
    element::{
        EngineId, desktop::current_window, engine_id, reduce_motion, set_app_url_with, watch_scroll,
    },
    keymap::Keystroke,
    prelude::*,
    url_scheme::HistoryBehavior,
};
use std::{cell::RefCell, collections::HashMap};
pub use viewport::OutlineScrollContainer;

#[derive(Clone, PartialEq)]
struct DocumentScope(Option<EngineId>, String);
impl DocumentScope {
    fn current() -> Self {
        Self(engine_id(), current_window().id().to_owned())
    }
}

struct TargetEntry {
    document: DocumentScope,
    id: Prop<SharedString>,
    target: MountedTarget,
}

#[derive(Clone, Copy)]
struct MountedTarget {
    element: ElementRef,
    keyboard_target: Signal<bool>,
    scroll_marker: ElementRef,
    scroll_offset: Signal<f32>,
}
impl MountedTarget {
    fn reveal(self, offset: f32, animated: bool) {
        let options = RevealOptions::default().animated(animated);
        if offset == 0. {
            self.element.reveal(options);
        } else {
            self.scroll_offset.set(offset);
            nsh_core::element::after_render(move || self.scroll_marker.reveal(options));
        }
    }

    fn focus(self) {
        if nsh_core::element::os() == nsh_core::platform::Os::Web {
            self.element.set_accessibility_focus();
            return;
        }
        // Native hosts focus a section only while it is a keyboard stop.
        // Remove that stop as soon as focus leaves the followed section.
        self.keyboard_target.set(true);
        nsh_core::element::after_render(move || {
            self.element.focus();
            self.element.set_accessibility_focus();
        });
    }
}

thread_local! {
    static TARGETS: RefCell<Vec<TargetEntry>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn heading_target(root: View, id: SharedString) -> View {
    register_target(root.native_id(&id), Prop::new(id))
}

/// Share the mounted view with outlines in the same window until its owner unmounts.
fn register_target(root: View, id: Prop<SharedString>) -> View {
    let element = element_ref();
    let keyboard_target = signal(false);
    let scroll_marker = element_ref();
    let scroll_offset = signal(0.);
    let target = MountedTarget {
        element,
        keyboard_target,
        scroll_marker,
        scroll_offset,
    };
    element.on_focus_out(move || keyboard_target.set(false));
    let document = DocumentScope::current();
    TARGETS.with_borrow_mut(|targets| {
        targets.push(TargetEntry {
            document,
            id,
            target,
        })
    });
    cleanup(move || {
        TARGETS.with_borrow_mut(|targets| targets.retain(|target| target.target.element != element))
    });
    root.element_ref(&element)
        .focusable(move || keyboard_target.get())
        .child(when(
            move || scroll_offset.get() != 0.,
            move || {
                view()
                    .absolute()
                    .top(move || px(-scroll_offset.get()))
                    .left(px(0.))
                    .size(px(1.))
                    .accessibility_elements_hidden(true)
                    .pointer_events(PointerEvents::None)
                    .element_ref(&scroll_marker)
            },
        ))
}

impl DocumentScope {
    fn target(&self, id: &str) -> Option<MountedTarget> {
        TARGETS.with_borrow(|targets| {
            targets
                .iter()
                .find(|target| {
                    &target.document == self
                        && target.id.get_untracked().as_ref() == id
                        && target.target.element.node().is_some()
                })
                .map(|target| target.target)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct OutlineTargetProps {
    /// The corresponding outline item's ID.
    pub id: Prop<SharedString>,
    /// Accessible name of the destination panel.
    pub label: Prop<Option<SharedString>>,
    /// Content of the destination panel.
    pub children: Prop<Option<crate::NodeContent>>,
}

/// A custom section that an Outline can scroll to and focus through a mounted ref.
#[component]
pub fn OutlineTarget(props: OutlineTargetProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let panel = view()
        .role(AccessibilityRole::Group)
        .optional_label(props.label)
        .child(super::chat::slot(props.children, cx.__host(), "children"));
    register_target(panel, props.id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum OutlineDensity {
    #[default]
    Default,
    Compact,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct OutlineProps {
    pub items: Prop<Vec<OutlineItem>>,
    pub active_id: Prop<Option<SharedString>>,
    pub label: Prop<Option<SharedString>>,
    #[prop(default)]
    pub density: Prop<OutlineDensity>,
    #[prop(default)]
    pub offset: Prop<f32>,
    #[prop(default)]
    pub scroll_container_ref: Prop<OutlineScrollContainer>,
    #[prop(default = true)]
    pub has_scroll_on_click: Prop<bool>,
    pub on_active_id_change: Prop<Option<CallbackProp<SharedString>>>,
    pub on_navigate_start: Prop<Option<CallbackProp<SharedString>>>,
    pub on_navigate_end: Prop<Option<CallbackProp<SharedString>>>,
}

fn notify(callback: Prop<Option<CallbackProp<SharedString>>>, id: SharedString) {
    if let Some(callback) = callback.get_untracked() {
        let reply = callback.call(id);
        spawn(async move {
            if let Err(error) = reply.await {
                eprintln!("Outline navigation callback: {error}");
            }
        });
    }
}

fn push_fragment(id: SharedString) {
    spawn(async move {
        let address = nsh_core::element::app_url().await.unwrap_or_default();
        let base = address.split('#').next().unwrap_or_default();
        let fragment = format!("{base}#{id}");
        let _ = set_app_url_with(fragment, HistoryBehavior::Push);
    });
}

#[derive(Clone)]
struct Navigation {
    document: DocumentScope,
    props: OutlineProps,
    active: Signal<Option<SharedString>>,
    pending: Stored<Option<SharedString>>,
    generation: Stored<u64>,
}
impl Navigation {
    fn changed(&self, id: SharedString) {
        self.active.set(Some(id.clone()));
        notify(self.props.on_active_id_change, id);
    }

    fn navigate(&self, id: SharedString) {
        let Some(target) = self.document.target(&id) else {
            let has_mounted_target = self
                .props
                .items
                .get_untracked()
                .iter()
                .any(|item| self.document.target(&item.id).is_some());
            if !has_mounted_target {
                if self.props.active_id.get_untracked().is_some() {
                    notify(self.props.on_active_id_change, id.clone());
                } else {
                    self.changed(id.clone());
                }
            }
            push_fragment(id);
            return;
        };
        if let Some(previous) = self.pending.replace(Some(id.clone())) {
            notify(self.props.on_navigate_end, previous);
        }
        let generation = self.generation.get().wrapping_add(1);
        self.generation.replace(generation);
        notify(self.props.on_navigate_start, id.clone());
        if self.props.active_id.get_untracked().is_some() {
            notify(self.props.on_active_id_change, id.clone());
        }
        push_fragment(id.clone());
        target.focus();
        let animate = !reduce_motion() && self.props.has_scroll_on_click.get_untracked();
        if self.props.has_scroll_on_click.get_untracked() {
            target.reveal(self.props.offset.get_untracked(), animate);
        }
        let nav = self.clone();
        spawn(async move {
            // Wait for the host to apply focus and reveal before observing their
            // final position. A second navigation balances the previous callback.
            let mut previous = None;
            let mut stable = 0;
            let start = next_frame().await;
            loop {
                if nav.generation.get() != generation {
                    return;
                }
                let position = target.element.measure().await.map(|m| m.page.y);
                if !animate || position.is_none() {
                    break;
                }
                let now = next_frame().await;
                if position == previous {
                    stable += 1;
                } else {
                    stable = 0;
                }
                if stable >= 3 || now.duration_since(start).as_secs_f32() > 2. {
                    break;
                }
                previous = position;
            }
            if nav.generation.get() != generation {
                return;
            }
            nav.pending.replace(None);
            if nav.props.active_id.get_untracked().is_none() {
                nav.changed(id.clone());
            }
            notify(nav.props.on_navigate_end, id);
        });
    }
}

/// Table of contents for document headings.
#[component]
pub fn Outline(props: OutlineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let nav = Navigation {
        document: DocumentScope::current(),
        props: props.clone(),
        active: signal(None),
        pending: stored(None),
        generation: stored(0),
    };
    let items = props.items;
    let active = nav.active;
    let controlled = props.active_id;
    let selected = computed(move || {
        controlled.get().or_else(|| {
            let rows = items.get();
            active
                .get()
                .filter(|id| rows.iter().any(|i| &i.id == id))
                .or_else(|| rows.first().map(|i| i.id.clone()))
        })
    });
    let scroll_root = props.scroll_container_ref;
    let scroll_nav = nav.clone();
    let scroll_generation = stored(0u64);
    watch_scroll(
        move || scroll_root.get().node(),
        move |event| {
            let nav = scroll_nav.clone();
            if controlled.get_untracked().is_some() || nav.pending.get().is_some() {
                return;
            }
            let at_start = event.offset.y.0 <= 0.;
            let at_end = !at_start
                && event.offset.y.0 + event.size.height.0 + 1. >= event.content_size.height.0;
            let version = scroll_generation.get().wrapping_add(1);
            scroll_generation.replace(version);
            spawn(async move {
                let Some(root_y) = scroll_root.get_untracked().page_y().await else {
                    return;
                };
                let threshold = root_y + nav.props.offset.get_untracked();
                let mut next = None;
                for item in items.get_untracked() {
                    let Some(target) = nav.document.target(&item.id) else {
                        continue;
                    };
                    let Some(pos) = target.element.measure().await else {
                        continue;
                    };
                    if at_end || next.is_none() || pos.page.y.0 <= threshold {
                        next = Some(item.id);
                    }
                    if at_start || (!at_end && pos.page.y.0 > threshold) {
                        break;
                    }
                }
                if version == scroll_generation.get()
                    && nav.pending.get().is_none()
                    && controlled.get_untracked().is_none()
                    && let Some(id) = next
                    && selected.get_untracked().as_ref() != Some(&id)
                {
                    nav.changed(id);
                }
            });
        },
    );
    let rects: Signal<HashMap<SharedString, Bounds<Points>>> = signal(HashMap::new());
    let active_bounds = computed(move || {
        let active_id = selected.get()?;
        rects.with(|map| map.get(&active_id).copied())
    });
    let indicator_spec = theme::MotionSpec::new(theme::DURATION_FAST_MIN, theme::EASE_STANDARD);

    view()
        .role(AccessibilityRole::Navigation)
        .web_element(WebElement::Nav)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| local("Table of contents", "目录").into())
        })
        .relative()
        .w_full()
        .style_with(|s| inline_row(s, effective_rtl()))
        .gap(px(2.))
        .child(
            // 2px pill-rounded track with sliding active indicator bar
            view()
                .relative()
                .w(px(2.))
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .absolute()
                        .top(px(0.))
                        .bottom(px(0.))
                        .left(px(0.))
                        .w(px(2.))
                        .rounded_full()
                        .bg(theme::border),
                )
                .child(
                    view()
                        .test_id("outline-indicator")
                        .absolute()
                        .top(px(0.))
                        .left(px(0.))
                        .w(px(2.))
                        .rounded_full()
                        .bg(theme::foreground)
                        .style_with(move |s| {
                            let s = theme::transition_surface(s, indicator_spec);
                            if let Some(b) = active_bounds.get() {
                                s.opacity(1.0).h(b.size.height).translate_y(b.origin.y)
                            } else {
                                s.opacity(0.0).h(px(0.)).translate_y(px(0.))
                            }
                        }),
                ),
        )
        .child(
            view()
                .role(AccessibilityRole::List)
                .web_element(WebElement::Ul)
                .flex_1()
                .min_w(px(0.))
                .gap(px(2.))
                .child(each(
                    move || items.get(),
                    |item| item.id.clone(),
                    move |item, _| {
                        let is_current =
                            computed(move || selected.get().as_ref() == Some(&item.get().id));
                        let press = nav.clone();
                        let space_nav = nav.clone();
                        let item_id_for_cleanup = item.get_untracked().id;
                        cleanup(move || {
                            if let Some(mut map) = rects.try_get()
                                && map.remove(&item_id_for_cleanup).is_some()
                            {
                                rects.try_set(map);
                            }
                        });
                        let link_view = interaction::transparent_interactive_chrome(
                            view()
                                .role(AccessibilityRole::Link)
                                .focusable(true)
                                .label(move || item.get().label)
                                .__link_href(move || Some(format!("#{}", item.get().id).into()))
                                .accessibility_state(move || AccessibilityState {
                                    current: is_current
                                        .get()
                                        .then_some(AccessibilityCurrent::Location),
                                    ..Default::default()
                                })
                                .capture_keys(|| {
                                    KeyCapture::keys([
                                        Keystroke::parse_with("space", false)
                                            .expect("valid space key"),
                                    ])
                                })
                                .w_full()
                                .min_w(px(0.))
                                .flex_row()
                                .items_center()
                                .rounded(theme::radius_element)
                                .no_underline()
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .pe(px(8.))
                                .ps(move || {
                                    px(match item.get().level {
                                        0..=2 => 12.,
                                        3 => 28.,
                                        4 => 44.,
                                        _ => 48.,
                                    })
                                })
                                .py(move || {
                                    px(if props.density.get() == OutlineDensity::Compact {
                                        4.
                                    } else {
                                        8.
                                    })
                                })
                                .style_with(move |s| {
                                    let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                                    if is_current.get() {
                                        s.text_color(theme::foreground())
                                            .font_weight(FontWeight::SEMIBOLD)
                                    } else {
                                        s.text_color(theme::secondary_foreground())
                                            .font_weight(FontWeight::NORMAL)
                                    }
                                })
                                .hover(|s| s.text_color(theme::foreground))
                                .on_press(move |event: &PressEvent| {
                                    if event.modifiers == Default::default() {
                                        press.navigate(item.get_untracked().id);
                                    }
                                })
                                .on_key_down(move |event: &KeyEvent| {
                                    if event.key == " " && event.modifiers == Default::default() {
                                        space_nav.navigate(item.get_untracked().id);
                                    }
                                })
                                .child(
                                    text(move || item.get().label)
                                        .min_w(px(0.))
                                        .w_full()
                                        .truncate(),
                                ),
                            || true,
                        );
                        view()
                            .web_element(WebElement::Li)
                            .w_full()
                            .min_w(px(0.))
                            .on_layout(move |bounds: &Bounds<Points>| {
                                let id = item.get_untracked().id;
                                let changed = rects
                                    .with_untracked(|map| map.get(&id).copied() != Some(*bounds));
                                if changed {
                                    rects.update(|map| {
                                        map.insert(id, *bounds);
                                    });
                                }
                            })
                            .child(link_view)
                    },
                )),
        )
}
