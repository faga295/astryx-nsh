//! Full-height slide-out navigation drawer and responsive toggle button for mobile viewports.
use super::{
    app_shell::use_app_shell_mobile,
    field::{effective_rtl, inline_row, local},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
    node_content::NodeContent,
};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ButtonVariant, HeadingLevel, IconColor, IconSize, button,
    heading, icon, theme,
};
use nsh_core::{
    AccessibilityState, NodeId,
    element::{EngineId, after_render, engine_id},
    prelude::*,
};
use std::{cell::RefCell, collections::HashMap, time::Duration};

#[derive(Default)]
struct MobileNavBinding {
    drawer: Vec<(NodeId, ElementRef)>,
    toggles: Vec<(NodeId, ElementRef, Signal<Option<ElementRef>>)>,
    last_opener: Option<ElementRef>,
    toggle_left_half: Vec<(ElementRef, bool)>,
    inactive_toggles: Vec<ElementRef>,
}

impl MobileNavBinding {
    fn refresh(&self) {
        let target = self.drawer.first().map(|(_, node)| *node);
        for (_, _, sig) in &self.toggles {
            sig.try_set(target);
        }
    }
}

thread_local! {
    static MOBILE_NAV_LINKS: RefCell<HashMap<(EngineId, SharedString), MobileNavBinding>> =
        RefCell::default();
}

fn binding_key(nav_id: SharedString, host: Option<NodeId>) -> Option<(EngineId, SharedString)> {
    let engine = engine_id()?;
    let key = if nav_id.is_empty() {
        match host {
            Some(id) => SharedString::from(format!("__standalone_mobile_nav_{id:?}__")),
            None => SharedString::new_static("__default_mobile_nav__"),
        }
    } else {
        nav_id
    };
    Some((engine, key))
}

fn register_drawer(host: NodeId, nav_id: SharedString, node: ElementRef) {
    let Some(key) = binding_key(nav_id, Some(host)) else {
        return;
    };
    MOBILE_NAV_LINKS.with_borrow_mut(|links| {
        let entry = links.entry(key.clone()).or_default();
        entry.drawer.push((host, node));
        entry.refresh();
    });
    cleanup(move || {
        MOBILE_NAV_LINKS.with_borrow_mut(|links| {
            if let Some(entry) = links.get_mut(&key) {
                entry.drawer.retain(|(id, _)| *id != host);
                entry.refresh();
                if entry.drawer.is_empty() && entry.toggles.is_empty() {
                    links.remove(&key);
                }
            }
        });
    });
}

fn register_toggle(
    host: NodeId,
    nav_id: SharedString,
    toggle_node: ElementRef,
    drawer_target: Signal<Option<ElementRef>>,
) {
    let Some(key) = binding_key(nav_id, None) else {
        return;
    };
    MOBILE_NAV_LINKS.with_borrow_mut(|links| {
        let entry = links.entry(key.clone()).or_default();
        entry.toggles.push((host, toggle_node, drawer_target));
        entry.refresh();
    });
    cleanup(move || {
        MOBILE_NAV_LINKS.with_borrow_mut(|links| {
            if let Some(entry) = links.get_mut(&key) {
                entry.toggles.retain(|(id, _, _)| *id != host);
                entry.toggle_left_half.retain(|(n, _)| *n != toggle_node);
                entry.inactive_toggles.retain(|n| *n != toggle_node);
                if entry.last_opener == Some(toggle_node) {
                    entry.last_opener = None;
                }
                if entry.drawer.is_empty() && entry.toggles.is_empty() {
                    links.remove(&key);
                }
            }
        });
    });
}

fn set_toggle_active(nav_id: SharedString, toggle_node: ElementRef, active: bool) {
    let Some(key) = binding_key(nav_id, None) else {
        return;
    };
    MOBILE_NAV_LINKS.with_borrow_mut(|links| {
        let entry = links.entry(key).or_default();
        entry.inactive_toggles.retain(|n| *n != toggle_node);
        if !active {
            entry.inactive_toggles.push(toggle_node);
        }
    });
}

fn is_toggle_inactive(nav_id: &SharedString, toggle_node: ElementRef) -> bool {
    let Some(key) = binding_key(nav_id.clone(), None) else {
        return false;
    };
    MOBILE_NAV_LINKS.with_borrow(|links| {
        links
            .get(&key)
            .is_some_and(|entry| entry.inactive_toggles.contains(&toggle_node))
    })
}

fn record_toggle_position(nav_id: SharedString, toggle_node: ElementRef, left_half: bool) {
    let Some(key) = binding_key(nav_id, None) else {
        return;
    };
    MOBILE_NAV_LINKS.with_borrow_mut(|links| {
        let entry = links.entry(key).or_default();
        if let Some(slot) = entry
            .toggle_left_half
            .iter_mut()
            .find(|(n, _)| *n == toggle_node)
        {
            slot.1 = left_half;
        } else {
            entry.toggle_left_half.push((toggle_node, left_half));
        }
    });
}

fn record_opener(nav_id: SharedString, toggle_node: ElementRef) {
    let Some(key) = binding_key(nav_id, None) else {
        return;
    };
    MOBILE_NAV_LINKS.with_borrow_mut(|links| {
        links.entry(key).or_default().last_opener = Some(toggle_node);
    });
}

fn resolve_opener(nav_id: SharedString, host: NodeId) -> (Option<ElementRef>, Option<bool>) {
    let Some(key) = binding_key(nav_id, Some(host)) else {
        return (None, None);
    };
    MOBILE_NAV_LINKS.with_borrow(|links| {
        let Some(entry) = links.get(&key) else {
            return (None, None);
        };
        let opener = entry
            .last_opener
            .or_else(|| entry.toggles.first().map(|(_, node, _)| *node));
        let cached_left = opener.and_then(|node| {
            entry
                .toggle_left_half
                .iter()
                .find(|(n, _)| *n == node)
                .map(|(_, left)| *left)
        });
        (opener, cached_left)
    })
}

fn restore_focus_on_close(
    restore_opener: Option<ElementRef>,
    shell_focus: Option<super::app_shell::AppShellDrawerFocus>,
    drawer_ref: ElementRef,
    nav_id: SharedString,
) {
    if let Some(opener) = restore_opener {
        if let Some(sf) = shell_focus {
            if is_toggle_inactive(&nav_id, opener) {
                sf.focus_main();
                return;
            }
            spawn(async move {
                let bounds = opener.measure().await;
                let visible = bounds
                    .is_some_and(|b| b.frame.size.width.0 > 0.0 && b.frame.size.height.0 > 0.0);
                if visible && !is_toggle_inactive(&nav_id, opener) {
                    after_answer(move || opener.focus_back(drawer_ref));
                } else {
                    sf.focus_main();
                }
            });
        } else {
            after_answer(move || opener.focus_back(drawer_ref));
        }
    } else if let Some(sf) = shell_focus
        && sf.is_drawer_empty.get_untracked()
    {
        sf.focus_main();
    }
}

/// Edge from which MobileNav opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum MobileNavSide {
    Start,
    End,
    #[default]
    Auto,
}

/// Props for MobileNav.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct MobileNavProps {
    /// Navigation content rendered inside the scrollable drawer body.
    pub children: Prop<NodeContent>,
    /// Controlled open state; falls back to AppShell mobile context when omitted.
    pub is_open: Prop<Option<bool>>,
    /// Optional header rendered alongside the close button (strings render as level-2 Heading).
    pub header: Prop<Option<NodeContent>>,
    /// Drawer width in points, clamped to 85% of viewport width. Defaults to 320.
    #[prop(default = 320.0)]
    pub width: Prop<f32>,
    /// Edge from which the drawer enters (`start`, `end`, or `auto`). Defaults to `auto`.
    #[prop(default)]
    pub side: Prop<MobileNavSide>,
    /// Accessible name for the drawer and its navigation landmark.
    pub label: Prop<Option<SharedString>>,
}

/// Events emitted by MobileNav.
#[derive(Clone, Debug, PartialEq, Event)]
pub enum MobileNavEvent {
    /// Emitted when the drawer requests to close (close button, backdrop press, or Escape).
    #[args(event)]
    OpenChange(bool),
}

/// Full-height modal navigation drawer for narrow viewports.
#[component]
pub fn MobileNav(props: MobileNavProps, cx: Scope<MobileNavEvent>) -> impl IntoElement {
    let host = cx.__host();
    super::media_theme::reset_media_theme_scope();
    super::top_nav::provide_drawer_top_nav_mode();
    if let Some(scope) = use_context::<super::app_shell::MobileShellScope>() {
        super::top_nav::register_shell_side_nav(scope.mobile_nav_id.get());
    }
    let shell = use_app_shell_mobile();
    let shell_focus = use_context::<super::app_shell::AppShellDrawerFocus>();
    let drawer_ref = element_ref();
    let nav_id = shell.mobile_nav_id;

    effect(move || {
        register_drawer(host, nav_id.get(), drawer_ref);
    });

    let is_open = move || {
        props
            .is_open
            .get()
            .unwrap_or_else(|| shell.is_mobile_nav_open.get())
    };
    let close = move || {
        shell.close_mobile_nav();
        cx.emit(MobileNavEvent::OpenChange(false));
    };

    let nav_label = move || -> SharedString {
        if let Some(explicit) = props.label.get().filter(|s| !s.trim().is_empty()) {
            return explicit;
        }
        if let Some(NodeContent::Text(title)) = props.header.get()
            && !title.trim().is_empty()
        {
            return title;
        }
        local("Navigation", "导航").into()
    };

    // For `side="auto"`, measure opener center vs viewport half; default to `'end'` if unresolved.
    let auto_left = signal(None::<bool>);
    let captured_opener = stored(None::<ElementRef>);
    let mounted = signal(is_open());
    let visible = signal(is_open());
    let was_open = stored(is_open());
    let anim_gen = stored(0u64);

    effect(move || {
        let open = is_open();
        let side = props.side.get();
        let prev = was_open.replace(open);
        let ticket = anim_gen.get().wrapping_add(1);
        anim_gen.replace(ticket);
        if open {
            let current_nav_id = nav_id.get();
            let (opener, cached_left) = resolve_opener(current_nav_id, host);
            captured_opener.replace(opener);
            let show_now = move || {
                mounted.set(true);
                if reduce_motion() {
                    visible.set(true);
                } else {
                    after_render(move || {
                        if anim_gen.get() == ticket {
                            visible.set(true);
                        }
                    });
                }
            };
            if side == MobileNavSide::Auto {
                if let Some(left) = cached_left {
                    auto_left.set(Some(left));
                    show_now();
                } else if let Some(trigger) = opener {
                    spawn(async move {
                        let vw = window().width.0;
                        let measured = if let Some(bounds) = trigger.measure().await
                            && vw > 0.0
                        {
                            let center_x = bounds.page.x.0 + bounds.frame.size.width.0 * 0.5;
                            Some(center_x < vw * 0.5)
                        } else {
                            None
                        };
                        if anim_gen.get() == ticket {
                            auto_left.set(measured);
                            show_now();
                        }
                    });
                } else {
                    auto_left.set(None);
                    show_now();
                }
            } else {
                show_now();
            }
        } else {
            visible.set(false);
            let restore_opener = if prev {
                captured_opener.replace(None)
            } else {
                None
            };
            if reduce_motion() {
                mounted.set(false);
                restore_focus_on_close(restore_opener, shell_focus, drawer_ref, nav_id.get());
            } else {
                let close_nav_id = nav_id.get();
                spawn(async move {
                    timer(Duration::from_millis(theme::DURATION_MEDIUM as u64)).await;
                    if anim_gen.get() == ticket {
                        mounted.set(false);
                        restore_focus_on_close(
                            restore_opener,
                            shell_focus,
                            drawer_ref,
                            close_nav_id,
                        );
                    }
                });
            }
        }
    });

    let is_left = move || {
        let rtl = effective_rtl();
        match props.side.get() {
            MobileNavSide::Start => !rtl,
            MobileNavSide::End => rtl,
            // Auto: measured trigger side, or default to logical `'end'` (`rtl` physical left).
            MobileNavSide::Auto => auto_left.get().unwrap_or(rtl),
        }
    };

    let drawer_width = move || px(props.width.get().max(0.0));

    dynamic(move || {
        let current_id = nav_id.get();
        if !mounted.get() {
            return view()
                .element_ref(&drawer_ref)
                .when(!current_id.is_empty(), |v| v.native_id(&current_id))
                .hidden()
                .accessibility_elements_hidden(true)
                .into_element();
        }
        let backdrop = interaction::non_button_pointer_activate(
            view()
                .absolute()
                .inset_0()
                .pointer_events(move || {
                    if visible.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .bg(theme::overlay_scrim())
                .style_with(move |s| {
                    theme::transition_opacity(s, theme::MotionSpec::MEDIUM).opacity(
                        if visible.get() { 1.0 } else { 0.0 },
                    )
                }),
            || false,
            move |_| close(),
        );
        let panel_id = current_id.clone();
        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .label(nav_label)
            .role(AccessibilityRole::Dialog)
            .close_on_escape(false)
            .close_on_backdrop_press(false)
            .close_on_swipe(false)
            .on_cancel(close)
            .flex_1()
            .child(backdrop)
            .child(super::table::layer_content(move || {
                super::top_nav::provide_drawer_top_nav_mode();
                let panel_id = panel_id.clone();
                let panel_surface = interaction::non_button_pointer_activate(
                    view()
                        .element_ref(&drawer_ref)
                        .when(!panel_id.is_empty(), |v| v.native_id(&panel_id))
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .pointer_events(move || {
                            if visible.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .style_with(move |s| {
                            let left = is_left();
                            let s = if left {
                                s.left(px(0.0)).border_r(px(1.0))
                            } else {
                                s.right(px(0.0)).border_l(px(1.0))
                            };
                            let s = theme::transition_transform(s, theme::MotionSpec::MEDIUM);
                            if visible.get() {
                                s.translate_x(px(0.0))
                            } else if left {
                                s.translate_x(relative(-1.0))
                            } else {
                                s.translate_x(relative(1.0))
                            }
                        })
                        .w(drawer_width)
                        .max_w(relative(0.85))
                        .border_color(theme::portal_border)
                        .bg(theme::surface)
                        .text_color(theme::portal_foreground)
                        .shadow_lg(),
                    || false,
                    |_| {},
                );
                panel_surface
                    .child(
                        view()
                            .style_with(|s| inline_row(s, effective_rtl()))
                            .items_center()
                            .min_h(px(48.0))
                            .px(px(8.0))
                            .flex_shrink_0()
                            .border_b(px(1.0))
                            .border_color(theme::border)
                            .style_with(move |s| {
                                if props.header.get().is_some() {
                                    s.justify_between()
                                } else {
                                    s.justify_end()
                                }
                            })
                            .child(dynamic(move || {
                                props.header.get().map(|header| match header {
                                    NodeContent::Text(title) => view()
                                        .ms(px(4.0))
                                        .child(heading(
                                            HeadingLevel::from(2),
                                            NodeContent::Text(title),
                                        ))
                                        .into_element(),
                                    other => other.render(host, "header"),
                                })
                            }))
                            .child(
                                button(move || local("Close navigation", "关闭导航"))
                                    .variant(ButtonVariant::Ghost)
                                    .is_icon_only(true)
                                    .icon(Some(NodeContent::new(|| icon("close"))))
                                    .on_click(close),
                            ),
                    )
                    .child(
                        scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .role(AccessibilityRole::Navigation)
                            .label(nav_label.clone())
                            .child(view().p(px(8.0)).child(dynamic(move || {
                                props.children.get().render(host, "children")
                            }))),
                    )
            }))
            .into_element()
    })
}

/// Props for MobileNavToggle.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct MobileNavToggleProps {
    /// Custom icon content replacing the default menu icon.
    pub children: Prop<Option<NodeContent>>,
    /// Accessible label for the toggle button. Defaults to "Open navigation".
    pub label: Prop<Option<SharedString>>,
    /// Optional additional click handler run after toggling the mobile drawer.
    pub on_click: Prop<Option<ButtonClickHandler>>,
}

/// Responsive button that opens/closes the AppShell mobile navigation drawer.
#[component]
pub fn MobileNavToggle(props: MobileNavToggleProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let shell = use_app_shell_mobile();
    let toggle_ref = element_ref();
    let drawer_target = signal(None::<ElementRef>);
    let nav_id = shell.mobile_nav_id;

    effect(move || {
        register_toggle(host, nav_id.get(), toggle_ref, drawer_target);
    });

    let toggle_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Open navigation", "打开导航").into())
    };

    when(
        move || shell.is_mobile.get() && shell.is_mobile_nav_enabled.get(),
        move || {
            let active_nav_id = nav_id.get();
            set_toggle_active(active_nav_id.clone(), toggle_ref, true);
            cleanup(move || set_toggle_active(active_nav_id, toggle_ref, false));
            theme::enable_icon_foreground_inheritance();
            interaction::interactive_chrome(
                view()
                    .element_ref(&toggle_ref)
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(toggle_label)
                    .accessibility_controls(move || drawer_target.get())
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(shell.is_mobile_nav_open.get()),
                        ..Default::default()
                    })
                    .size(px(32.0))
                    .min_w(px(32.0))
                    .min_h(px(32.0))
                    .flex_shrink_0()
                    .rounded(theme::radius_element)
                    .items_center()
                    .justify_center()
                    .text_color(theme::foreground)
                    .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
                    .on_layout(move |_: &Bounds<Points>| {
                        let current_nav_id = nav_id.get();
                        spawn(async move {
                            let vw = window().width.0;
                            if let Some(bounds) = toggle_ref.measure().await
                                && vw > 0.0
                            {
                                let center_x = bounds.page.x.0 + bounds.frame.size.width.0 * 0.5;
                                record_toggle_position(
                                    current_nav_id,
                                    toggle_ref,
                                    center_x < vw * 0.5,
                                );
                            }
                        });
                    })
                    .on_press(move |press: &PressEvent| {
                        record_opener(nav_id.get(), toggle_ref);
                        shell.toggle_mobile_nav();
                        if let Some(handler) = props.on_click.get_untracked() {
                            let event = ButtonClickEvent::new(*press);
                            let fut = event.dispatch_to(&handler);
                            spawn(async move {
                                let _ = fut.await;
                            });
                        }
                    })
                    .child(dynamic(move || match props.children.get() {
                        Some(custom) => custom.render(host, "children"),
                        None => icon("menu")
                            .size(IconSize::Sm)
                            .color(IconColor::Inherit)
                            .into_element(),
                    })),
                || true,
                interaction::transparent_fill,
                InteractiveChromeOptions {
                    overlay: true,
                    press_scale: true,
                    focus_ring: FocusRingTone::Accent,
                },
            )
        },
    )
}
