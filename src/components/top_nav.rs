use super::{
    breadcrumbs::BreadcrumbCurrent,
    field::{effective_rtl, inline_row, local},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
    nav_menu::NavHoverController,
};
use crate::{
    ButtonClickHandler, ButtonElevation, ButtonSize, GridColumns, IconColor, IconSize, LinkComponentType,
    LinkDestination, LinkDownload, LinkReferrerPolicy, LinkTextType, NodeContent, SpacingStep,
    SyncCallbackProp, TextColor, TextType, theme,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, LineHeight,
    element::{EngineId, ImageSrc, KeyOptions, after_render, engine_id, open_url},
    keymap::When,
    prelude::*,
    time::{Instant, now},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

#[derive(Default)]
struct ShellSideNavEntry {
    count: usize,
    listeners: Vec<Signal<u64>>,
}

thread_local! {
    static SHELL_SIDE_NAVS: RefCell<HashMap<(EngineId, SharedString), ShellSideNavEntry>> =
        RefCell::new(HashMap::new());
}

fn notify_shell_side_nav_listeners(listeners: Vec<Signal<u64>>) {
    for sig in listeners {
        if let Some(v) = sig.try_get() {
            let _ = sig.try_set(v.wrapping_add(1));
        }
    }
}

/// Registers an active `SideNav` or `MobileNav` belonging to an `AppShell` mobile drawer scope
/// so `TopNav` knows the shell drawer renders its own navigation rather than projecting `TopNav`.
pub(super) fn register_shell_side_nav(mobile_nav_id: SharedString) {
    let Some(engine) = engine_id() else {
        return;
    };
    let key = (engine, mobile_nav_id);
    let listeners = SHELL_SIDE_NAVS.with(|map| {
        let mut map = map.borrow_mut();
        let entry = map.entry(key.clone()).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.listeners.clone()
    });
    notify_shell_side_nav_listeners(listeners);
    cleanup(move || {
        let listeners = SHELL_SIDE_NAVS.with(|map| {
            let mut map = map.borrow_mut();
            if let Some(entry) = map.get_mut(&key) {
                entry.count = entry.count.saturating_sub(1);
                let out = entry.listeners.clone();
                if entry.count == 0 && entry.listeners.is_empty() {
                    map.remove(&key);
                }
                out
            } else {
                Vec::new()
            }
        });
        notify_shell_side_nav_listeners(listeners);
    });
}

fn subscribe_shell_side_nav(mobile_nav_id: SharedString) -> Signal<u64> {
    let tick = signal(0u64);
    let Some(engine) = engine_id() else {
        return tick;
    };
    let key = (engine, mobile_nav_id);
    SHELL_SIDE_NAVS.with(|map| {
        map.borrow_mut()
            .entry(key.clone())
            .or_default()
            .listeners
            .push(tick);
    });
    cleanup(move || {
        SHELL_SIDE_NAVS.with(|map| {
            let mut map = map.borrow_mut();
            if let Some(entry) = map.get_mut(&key) {
                entry.listeners.retain(|sig| *sig != tick);
                if entry.count == 0 && entry.listeners.is_empty() {
                    map.remove(&key);
                }
            }
        });
    });
    tick
}

fn has_shell_side_nav(mobile_nav_id: &SharedString) -> bool {
    let Some(engine) = engine_id() else {
        return false;
    };
    SHELL_SIDE_NAVS.with(|map| {
        map.borrow()
            .get(&(engine, mobile_nav_id.clone()))
            .is_some_and(|entry| entry.count > 0)
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TopNavRenderMode {
    #[default]
    Default,
    #[prop(rename = "mobile-bar")]
    MobileBar,
    Drawer,
}

#[derive(Clone, Copy)]
struct TopNavRenderContext(Memo<TopNavRenderMode>);

pub(super) fn provide_drawer_top_nav_mode() {
    provide_context(TopNavRenderContext(computed(|| TopNavRenderMode::Drawer)));
}

#[derive(Clone, Copy)]
struct TopNavActiveMenu {
    active: Signal<Option<u64>>,
    next_id: Stored<u64>,
}

impl TopNavActiveMenu {
    fn new() -> Self {
        Self {
            active: signal(None),
            next_id: stored(1),
        }
    }
    fn alloc(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.replace(id.wrapping_add(1));
        id
    }
    fn claim(&self, id: u64) {
        self.active.set(Some(id));
    }
    fn release(&self, id: u64) {
        if self.active.get_untracked() == Some(id) {
            self.active.set(None);
        }
    }
}

#[derive(Clone)]
struct TopNavMegaClose(std::rc::Rc<dyn Fn()>);

fn translucent_surface_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgb(0xffffff).opacity(0.8), rgb(0x262626).opacity(0.8))
}

fn muted_surface_bg() -> AdaptiveColor {
    AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b)
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavProps {
    pub heading: Prop<Option<NodeContent>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub children: Prop<Option<NodeContent>>,
    pub center_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub label: Prop<Option<SharedString>>,
}

/// Top navigation bar organizing heading, start, center, and end slots.
#[component]
pub fn TopNav(props: TopNavProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let nav_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Top navigation", "顶部导航").into())
    };
    let start_slot = move || props.start_content.get().or_else(|| props.children.get());
    let shell_slot = super::app_shell::current_app_shell_top_nav_slot();
    super::app_shell::reset_app_shell_top_nav_slot();
    let standalone = move || !shell_slot.is_some_and(|slot| slot.matches(host));
    let inherited_mode = use_context::<TopNavRenderContext>().map(|ctx| ctx.0);
    let shell_mobile = use_context::<super::app_shell::MobileShellScope>();
    let shell_side_nav_tick =
        shell_mobile.map(|s| subscribe_shell_side_nav(s.mobile_nav_id.get()));
    let render_mode = computed(move || {
        if let Some(mode) = inherited_mode {
            return mode.get();
        }
        if let Some(tick) = shell_side_nav_tick {
            let _ = tick.get();
        }
        if !standalone()
            && shell_mobile
                .is_some_and(|s| s.is_mobile.get() && s.is_mobile_nav_enabled.get())
        {
            let in_app_shell_drawer = shell_mobile.is_some_and(|s| {
                s.is_mobile_nav_open.get() && !has_shell_side_nav(&s.mobile_nav_id.get())
            });
            if in_app_shell_drawer {
                TopNavRenderMode::Drawer
            } else {
                TopNavRenderMode::MobileBar
            }
        } else {
            TopNavRenderMode::Default
        }
    });
    provide_context(TopNavRenderContext(render_mode));
    provide_context(TopNavActiveMenu::new());

    dynamic(move || match render_mode.get() {
        TopNavRenderMode::Drawer => {
            let has_collapsible = start_slot().is_some() || props.center_content.get().is_some();
            if !has_collapsible {
                return view().into_element();
            }
            view()
                .w_full()
                .flex_col()
                .gap(px(2.))
                .role(AccessibilityRole::Navigation)
                .label(nav_label)
                .child(dynamic(move || {
                    props.heading.get().map(|c| {
                        view()
                            .px(px(8.))
                            .py(px(4.))
                            .child(c.render(host, "heading"))
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    start_slot().map(|c| c.render(host, "startContent"))
                }))
                .child(dynamic(move || {
                    props
                        .center_content
                        .get()
                        .map(|c| c.render(host, "centerContent"))
                }))
                .into_element()
        }
        TopNavRenderMode::MobileBar => {
            view()
                .w_full()
                .min_h(px(48.))
                .p(px(8.))
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_center()
                .justify_between()
                .gap(px(8.))
                .style_when(standalone, |s| s.bg(translucent_surface_bg))
                .role(AccessibilityRole::Navigation)
                .label(nav_label)
                .child(
                    view()
                        .flex_shrink(1.0_f32)
                        .min_w(px(0.))
                        .child(dynamic(move || {
                            props.heading.get().map(|c| c.render(host, "heading"))
                        })),
                )
                .child(
                    view()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(4.))
                        .child(dynamic(move || {
                            props
                                .end_content
                                .get()
                                .map(|c| c.render(host, "endContent"))
                        })),
                )
                .into_element()
        }
        TopNavRenderMode::Default => view()
            .w_full()
            .min_h(px(48.))
            .p(px(8.))
            .style_with(|s| inline_row(s, effective_rtl()))
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .style_when(standalone, |s| s.bg(translucent_surface_bg))
            .role(AccessibilityRole::Navigation)
            .label(nav_label)
            .child(
                view()
                    .style_with(|s| inline_row(s, effective_rtl()))
                    .items_center()
                    .gap(px(12.))
                    .child(dynamic(move || {
                        props
                            .heading
                            .get()
                            .map(|c| c.render(host, "heading"))
                    }))
                    .child(dynamic(move || {
                        start_slot().map(|c| c.render(host, "startContent"))
                    })),
            )
            .child(when(
                move || props.center_content.get().is_some(),
                move || {
                    view()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .gap(px(4.))
                        .child(dynamic(move || {
                            props
                                .center_content
                                .get()
                                .map(|c| c.render(host, "centerContent"))
                        }))
                },
            ))
            .child(when(
                move || props.end_content.get().is_some(),
                move || {
                    view()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .gap(px(4.))
                        .child(dynamic(move || {
                            props
                                .end_content
                                .get()
                                .map(|c| c.render(host, "endContent"))
                        }))
                },
            ))
            .into_element(),
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavHeadingProps {
    pub logo: Prop<Option<NodeContent>>,
    pub logo_label: Prop<Option<SharedString>>,
    pub heading: Prop<Option<SharedString>>,
    pub heading_href: Prop<Option<SharedString>>,
    pub superheading: Prop<Option<SharedString>>,
    pub superheading_href: Prop<Option<SharedString>>,
    pub subheading: Prop<Option<SharedString>>,
    pub subheading_href: Prop<Option<SharedString>>,
    pub header_end_content: Prop<Option<NodeContent>>,
    pub menu: Prop<Option<NodeContent>>,
}

/// Brand logo, product title, optional super/subheadings, and optional switcher popover menu for TopNav.
#[component]
pub fn TopNavHeading(props: TopNavHeadingProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let owner = Owner::current();
    super::link::provide_link_render_host(host);
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let ctrl = NavHoverController::new(false);
    let menu_presence = theme::LayerPresence::new(
        move || ctrl.open.get(),
        theme::DURATION_EXIT,
        false,
    );
    let trigger_anchor = element_ref();
    let chevron_trigger_ref = element_ref();
    let replica_ref = element_ref();
    let panel_ref = element_ref();
    let anchor_size = signal((px(180.), px(32.)));
    let want_focus_first = signal(false);
    let menu_mounted = signal(false);
    let menu_generation = signal(0u64);
    let menu_freeze_depth = signal(0u32);
    let close_and_restore: Rc<dyn Fn(bool)> = Rc::new(move |restore_focus: bool| {
        let should_restore = restore_focus || ctrl.has_focus_untracked();
        want_focus_first.set(false);
        if restore_focus {
            ctrl.dismiss_overlapping();
        } else {
            ctrl.dismiss();
        }
        if should_restore {
            chevron_trigger_ref.focus_back(panel_ref);
        } else {
            panel_ref.blur();
        }
    });
    ctrl.track_trigger(chevron_trigger_ref);
    ctrl.bind_escape_overlapping(
        chevron_trigger_ref,
        || true,
        Some(Rc::new(move || want_focus_first.set(false))),
    );
    provide_context(super::nav_menu::NavHeadingCloseScope {
        owner,
        open: ctrl.open,
        close: close_and_restore.clone(),
        want_focus_first,
        menu_mounted,
        menu_generation,
        menu_freeze_depth,
    });

    let title_block = move |interactive_links: bool| {
        let mut col = view().gap(px(1.));
        if let Some(sup) = props.superheading.get() {
            col = col.child(
                if interactive_links
                    && let Some(href) = props.superheading_href.get()
                {
                    crate::link(NodeContent::Text(sup))
                        .href(Some(LinkDestination::Path(href)))
                        .text_type(LinkTextType::Builtin(TextType::Supporting))
                        .color(Some(TextColor::Secondary.into()))
                        .has_underline(false)
                        .into_element()
                } else {
                    text(sup)
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(16.)))
                        .text_color(theme::secondary_foreground)
                        .into_element()
                },
            );
        }
        if let Some(h) = props.heading.get() {
            col = col.child(
                if interactive_links
                    && let Some(href) = props.heading_href.get()
                    && props.menu.get().is_none()
                {
                    crate::link(NodeContent::Text(h))
                        .href(Some(LinkDestination::Path(href)))
                        .text_type(LinkTextType::Builtin(TextType::Large))
                        .color(Some(TextColor::Primary.into()))
                        .has_underline(false)
                        .into_element()
                } else {
                    text(h)
                        .text_size(px(17.))
                        .line_height(LineHeight::Points(px(24.)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground)
                        .into_element()
                },
            );
        }
        if let Some(sub) = props.subheading.get() {
            col = col.child(
                if interactive_links
                    && let Some(href) = props.subheading_href.get()
                {
                    crate::link(NodeContent::Text(sub))
                        .href(Some(LinkDestination::Path(href)))
                        .text_type(LinkTextType::Builtin(TextType::Supporting))
                        .color(Some(TextColor::Secondary.into()))
                        .has_underline(false)
                        .into_element()
                } else {
                    text(sub)
                        .text_size(px(12.))
                        .line_height(LineHeight::Points(px(16.)))
                        .text_color(theme::secondary_foreground)
                        .into_element()
                },
            );
        }
        col
    };

    let make_row = move |interactive_links: bool| {
        view()
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(8.))
            .child(dynamic(move || {
                props.logo.get().map(|logo| logo.render(host, "logo"))
            }))
            .child(dynamic(move || title_block(interactive_links)))
            .child(dynamic(move || {
                props
                    .header_end_content
                    .get()
                    .map(|c| c.render(host, "headerEndContent"))
            }))
    };

    let focus_menu_or_replica = move || {
        want_focus_first.set(true);
        after_render(move || {
            if !ctrl.open.get_untracked() {
                return;
            }
            if !menu_mounted.get_untracked() && want_focus_first.get_untracked() {
                replica_ref.focus();
            }
        });
    };

    let has_menu = computed(move || props.menu.get().is_some());
    dynamic(move || {
        if has_menu.get() {
            let resolved_label = move || {
                props
                    .heading
                    .get()
                    .or_else(|| props.logo_label.get())
                    .unwrap_or_else(|| local("Navigation menu", "导航菜单").into())
            };
            let menu_btn_label =
                move || format!("{}, {}", resolved_label(), local("Open menu", "打开菜单"));
            let close_btn_label =
                move || format!("{}, {}", resolved_label(), local("Close menu", "关闭菜单"));
            let focus_open = focus_menu_or_replica.clone();
            let trigger_toggle: Rc<dyn Fn()> = Rc::new(move || {
                if ctrl.toggle_from_click() {
                    focus_open();
                }
            });
            let trigger_inline = super::media_theme::restore_media_theme_scope(outer_media, move || {
                view()
                    .element_ref(&trigger_anchor)
                    .on_layout(move |bounds: &Bounds<Points>| {
                        if !menu_presence.rendered.get_untracked()
                            && bounds.size.width.0 > 0.
                            && bounds.size.height.0 > 0.
                        {
                            anchor_size.set((bounds.size.width, bounds.size.height));
                        }
                    })
                    .on_mouse_enter(move |_: &MouseEvent| {
                        ctrl.on_trigger_enter(150, None);
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        ctrl.on_trigger_leave(200);
                    })
                    .child({
                        theme::enable_icon_foreground_inheritance();
                        let content_slot = dynamic(move || {
                            if menu_presence.rendered.get() {
                                let (w, h) = anchor_size.get_untracked();
                                // chevron_btn (28px) + gap (4px) = 32px
                                let row_w = px((w.0 - 32.0).max(0.0));
                                view()
                                    .w(row_w)
                                    .h(h)
                                    .min_h(px(32.))
                                    .accessibility_elements_hidden(true)
                                    .into_element()
                            } else {
                                make_row(true).into_element()
                            }
                        });
                        let chevron_btn = interaction::interactive_chrome(
                            view()
                                .element_ref(&chevron_trigger_ref)
                                .role(AccessibilityRole::Button)
                                .focusable(move || !ctrl.open.get())
                                .accessibility_elements_hidden(move || ctrl.open.get())
                                .pointer_events(move || {
                                    if ctrl.open.get() {
                                        PointerEvents::None
                                    } else {
                                        PointerEvents::Auto
                                    }
                                })
                                .opacity(move || if ctrl.open.get() { 0.0_f32 } else { 1.0_f32 })
                                .label(menu_btn_label)
                                .accessibility_state(move || AccessibilityState {
                                    expanded: Some(ctrl.open.get()),
                                    has_popup: true,
                                    ..Default::default()
                                })
                                .size(px(28.))
                                .min_w(px(28.))
                                .min_h(px(28.))
                                .flex_shrink_0()
                                .rounded(theme::radius_element)
                                .items_center()
                                .justify_center()
                                .text_color(theme::secondary_foreground)
                                .style_with(|s| {
                                    theme::transition_colors(s, theme::MotionSpec::FAST)
                                })
                                .on_press({
                                    let toggle = trigger_toggle.clone();
                                    move || toggle()
                                })
                                .child(
                                    view()
                                        .items_center()
                                        .justify_center()
                                        .style_with(move |s| {
                                            theme::chevron_rotation(s, ctrl.open.get())
                                        })
                                        .child(
                                            crate::icon("chevronDown")
                                                .size(IconSize::Sm)
                                                .color(IconColor::Inherit),
                                        ),
                                ),
                            move || !ctrl.open.get(),
                            interaction::transparent_fill,
                            InteractiveChromeOptions::default(),
                        );
                        view()
                            .style_with(|s| inline_row(s, effective_rtl()))
                            .items_center()
                            .gap(px(4.))
                            .child(content_slot)
                            .child(chevron_btn)
                    })
            });
            let close_for_overlay = close_and_restore.clone();
            let focus_for_replica = focus_menu_or_replica;
            view()
                .child(trigger_inline)
                .child(when(
                    move || menu_presence.rendered.get(),
                    move || {
                        let closing = move || {
                            menu_presence.rendered.get() && !ctrl.open.get()
                        };
                        let displayed_menu = signal(untracked(|| props.menu.get()));
                        effect(move || {
                            if menu_freeze_depth.get() > 0 || !ctrl.open.get() {
                                return;
                            }
                            let next = props.menu.get();
                            if untracked(|| displayed_menu.get()) != next {
                                displayed_menu.set(next);
                            }
                        });
                        let aw = anchor_size.get_untracked().0;
                        let close_cancel = close_for_overlay.clone();
                        let close_layer = close_for_overlay.clone();
                        let focus_replica = focus_for_replica;
                        super::anchored_overlay::AnchoredOverlay::new(
                            super::anchored_overlay::AnchorSource::Node(trigger_anchor),
                            closing,
                        )
                            .placement(Placement::Bottom)
                            .align(Align::Start)
                            .offset(move || px(-(anchor_size.get().1.0 + 4.0)))
                            .margin(px(8.))
                            .build()
                            .role(AccessibilityRole::None)
                            .on_cancel(move || close_cancel(true))
                            .on_press_outside(move |_: &Point<Points>| {
                                want_focus_first.set(false);
                                ctrl.dismiss();
                                panel_ref.blur();
                            })
                            .child(super::table::layer_content(move || {
                                provide_context(super::nav_menu::NavHeadingCloseScope {
                                    owner,
                                    open: ctrl.open,
                                    close: close_layer.clone(),
                                    want_focus_first,
                                    menu_mounted,
                                    menu_generation,
                                    menu_freeze_depth,
                                });
                                theme::enable_icon_foreground_inheritance();
                                let close_btn = close_layer.clone();
                                let focus_btn = focus_replica.clone();
                                let replica = interaction::transparent_interactive_chrome(
                                    view()
                                        .element_ref(&replica_ref)
                                        .role(AccessibilityRole::Button)
                                        .focusable(move || ctrl.open.get())
                                        .label(close_btn_label)
                                        .w_full()
                                        .min_h(px(32.))
                                        .px(px(8.))
                                        .py(px(4.))
                                        .mb(px(4.))
                                        .rounded(theme::radius_inner)
                                        .style_with(|s| inline_row(s, effective_rtl()))
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.))
                                        .on_press(move || {
                                            if !ctrl.open.get_untracked() {
                                                return;
                                            }
                                            if ctrl.confirm_hover_open() {
                                                focus_btn();
                                            } else {
                                                close_btn(true);
                                            }
                                        })
                                        .child(make_row(false))
                                        .child(
                                            view()
                                                .size(px(28.))
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .text_color(theme::secondary_foreground)
                                                .style_with(|s| theme::chevron_rotation(s, true))
                                                .child(
                                                    crate::icon("chevronDown")
                                                        .size(IconSize::Sm)
                                                        .color(IconColor::Inherit),
                                                ),
                                        ),
                                    || true,
                                );
                                ctrl.track_panel(panel_ref);
                                view()
                                    .element_ref(&panel_ref)
                                    .min_w(px((aw.0 + 8.0).max(220.0)))
                                    .p(px(4.))
                                    .rounded(theme::radius_container)
                                    .border(px(1.))
                                    .border_color(theme::portal_border)
                                    .bg(theme::surface)
                                    .text_color(theme::portal_foreground)
                                    .shadow_lg()
                                    .style_with(move |s| {
                                        theme::layer_enter_style(
                                            s,
                                            menu_presence.entered.get(),
                                            theme::LayerMotionPlacement::Below,
                                            effective_rtl(),
                                        )
                                    })
                                    .on_mouse_enter(move |_: &MouseEvent| ctrl.on_panel_enter())
                                    .on_mouse_leave(move |_: &MouseEvent| ctrl.on_panel_leave(200))
                                    .child(replica)
                                    .child(dynamic(move || {
                                        displayed_menu.get().map(|m| m.render(host, "menu"))
                                    }))
                            }))
                    },
                ))
                .into_element()
        } else {
            super::media_theme::restore_media_theme_scope(outer_media, move || make_row(true))
                .into_element()
        }
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavItemProps {
    pub label: Prop<SharedString>,
    pub children: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    pub href: Prop<Option<SharedString>>,
    pub target: Prop<Option<SharedString>>,
    pub rel: Prop<Option<SharedString>>,
    pub download: Prop<Option<LinkDownload>>,
    pub referrer_policy: Prop<Option<LinkReferrerPolicy>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    #[prop(default)]
    pub is_selected: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub is_icon_only: Prop<bool>,
    pub icon: Prop<Option<NodeContent>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub tooltip: Prop<Option<SharedString>>,
}

/// Top-level navigation link or button inside TopNav.
#[component]
pub fn TopNavItem(props: TopNavItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    theme::enable_icon_foreground_inheritance();
    let tip = move || {
        props
            .tooltip
            .get()
            .or_else(|| props.is_icon_only.get().then(|| props.label.get()))
            .unwrap_or_default()
    };
    let render_mode_ctx = use_context::<TopNavRenderContext>().map(|ctx| ctx.0);
    let mobile_shell = use_context::<super::app_shell::MobileShellScope>();
    let in_drawer = move || render_mode_ctx.is_some_and(|m| m.get() == TopNavRenderMode::Drawer);
    let close_mobile_drawer = move || {
        if in_drawer()
            && let Some(shell) = mobile_shell
            && shell.is_mobile.get_untracked()
        {
            shell.close_mobile_nav();
        }
    };
    let wrapped_click_handler = move || {
        let original = props.click_handler.get();
        if !in_drawer() {
            return original;
        }
        Some(ButtonClickHandler::new(move |event| {
            if let Some(handler) = original.clone() {
                if let Some(result) = handler.call_script_now(event.clone()) {
                    let _ = result;
                    close_mobile_drawer();
                } else {
                    let reply = handler.call(event);
                    spawn(async move {
                        let _ = reply.await;
                    });
                    close_mobile_drawer();
                }
            } else {
                close_mobile_drawer();
            }
        }))
    };
    let enabled = move || !props.is_disabled.get();
    let item_height = move || {
        px(match props.size.get() {
            ButtonSize::Sm => 28.,
            ButtonSize::Md => 32.,
            ButtonSize::Lg => 36.,
        })
    };
    let current_page = computed(move || {
        props
            .is_selected
            .get()
            .then_some(AccessibilityCurrent::Page)
    });

    let content = move || {
        let fill = move || {
            if props.is_selected.get() {
                theme::neutral()
            } else {
                interaction::transparent_fill()
            }
        };
        interaction::interactive_chrome(
            view()
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_center()
                .style_when(in_drawer, |s| s.w_full())
                .min_h(item_height)
                .gap(px(6.))
                .px(px(12.))
                .py(px(6.))
                .rounded(theme::radius_element)
                .bg(fill)
                .style_with(move |s| {
                    let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                    let s = if props.is_disabled.get() {
                        s.opacity(0.5).text_color(theme::text_disabled())
                    } else if props.is_selected.get() {
                        s.font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::foreground())
                    } else {
                        s.font_weight(FontWeight::NORMAL)
                            .text_color(theme::secondary_foreground())
                    };
                    s
                })
                .hover(move |s| {
                    s.style_when(enabled, |st| st.text_color(theme::foreground))
                })
                .child(dynamic(move || {
                    props.icon.get().map(|i| {
                        view()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .child(super::icon::render_icon(&i, host, "icon", px(16.)))
                    })
                }))
                .child(when(
                    move || !props.is_icon_only.get(),
                    move || {
                        dynamic(move || {
                            if let Some(children) = props.children.get() {
                                children.render(host, "children")
                            } else {
                                text(props.label)
                                    .text_size(px(14.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .into_element()
                            }
                        })
                    },
                )),
            enabled,
            fill,
            InteractiveChromeOptions {
                overlay: true,
                press_scale: false,
                focus_ring: FocusRingTone::Accent,
            },
        )
    };

    super::link::provide_link_render_host(host);
    provide_context(BreadcrumbCurrent(current_page));
    dynamic(move || {
        if let Some(href) = props.href.get().filter(|s| super::valid_destination(s))
            && !props.is_disabled.get()
        {
            if let Some(renderer) = super::nav_menu::custom_link_renderer(props.link_as.get()) {
                let min_h = match props.size.get() {
                    ButtonSize::Sm => 28.,
                    ButtonSize::Md => 32.,
                    ButtonSize::Lg => 36.,
                };
                return view()
                    .relative()
                    .style_when(in_drawer, |s| s.w_full())
                    .tooltip(super::field::tip(tip))
                    .child(content())
                    .child(super::nav_menu::render_custom_link_overlay(
                        super::nav_menu::CustomLinkOverlay {
                            renderer,
                            host,
                            key: format!("top-nav-link:{host}"),
                            href,
                            label: Some(props.label.get()),
                            target: props.target.get(),
                            rel: props.rel.get(),
                            is_external_link: false,
                            tooltip: {
                                let t = tip();
                                (!t.is_empty()).then_some(t)
                            },
                            min_height: min_h,
                            click_handler: props.click_handler.get(),
                            on_activate: Some(Rc::new(close_mobile_drawer)),
                            current: Some(current_page),
                        },
                    ))
                    .into_element();
            }
            return view()
                .tooltip(super::field::tip(tip))
                .child(
                    crate::link(NodeContent::new(content))
                        .href(Some(LinkDestination::Path(href)))
                        .target(props.target)
                        .rel(props.rel)
                        .download(props.download)
                        .referrer_policy(props.referrer_policy)
                        .link_as(props.link_as)
                        .click_handler(wrapped_click_handler())
                        .label(move || Some(props.label.get()))
                        .has_underline(false),
                )
                .into_element();
        }
        interaction::interactive_cursor(
            view()
                .style_when(in_drawer, |s| s.w_full())
                .focusable(enabled)
                .disabled(props.is_disabled)
                .role(AccessibilityRole::Button)
                .label(props.label)
                .accessibility_state(move || AccessibilityState {
                    current: current_page.get(),
                    ..Default::default()
                })
                .tooltip(super::field::tip(tip))
                .rounded(theme::radius_element)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_press(move |p: &PressEvent| {
                    if !props.is_disabled.get_untracked() {
                        super::interactive_card::activate(
                            *p,
                            props.click_handler.get_untracked(),
                            None,
                        );
                        close_mobile_drawer();
                    }
                })
                .child(content()),
            enabled,
        )
        .into_element()
    })
}

fn render_nav_dropdown_trigger(
    trigger_ref: ElementRef,
    label: Prop<SharedString>,
    ctrl: NavHoverController,
    has_popup_menu: bool,
    on_toggle: impl Fn(&PressEvent) + 'static,
) -> View {
    theme::enable_icon_foreground_inheritance();
    let fill = move || {
        if ctrl.open.get() {
            theme::button_hover(interaction::transparent_fill())
        } else {
            interaction::transparent_fill()
        }
    };
    interaction::interactive_chrome(
        view()
            .element_ref(&trigger_ref)
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(label)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(ctrl.open.get()),
                has_popup: has_popup_menu,
                ..Default::default()
            })
            .h(px(32.))
            .min_h(px(32.))
            .px(px(12.))
            .py(px(6.))
            .gap(px(4.))
            .rounded(theme::radius_element)
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .bg(fill)
            .text_size(px(14.))
            .line_height(LineHeight::Points(px(20.)))
            .font_weight(FontWeight::NORMAL)
            .style_with(move |s| {
                let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                if ctrl.open.get() {
                    s.text_color(theme::foreground())
                } else {
                    s.text_color(theme::secondary_foreground())
                }
            })
            .hover(|s| s.text_color(theme::foreground))
            .on_press(on_toggle)
            .child(text(label))
            .child(
                view()
                    .size(px(14.))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| theme::chevron_rotation(s, ctrl.open.get()))
                    .child(
                        crate::icon("chevronDown")
                            .size(IconSize::Sm)
                            .color(IconColor::Inherit),
                    ),
            ),
        || true,
        fill,
        InteractiveChromeOptions {
            overlay: true,
            press_scale: false,
            focus_ring: FocusRingTone::Accent,
        },
    )
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TopNavMenuItemData {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub icon: Option<NodeContent>,
    pub href: Option<SharedString>,
    #[prop(rename = "onClick")]
    pub on_click: Option<SyncCallbackProp<()>>,
    pub has_close_on_select: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavMenuProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub items: Prop<Vec<TopNavMenuItemData>>,
    #[prop(default = 150)]
    pub delay: Prop<u32>,
    #[prop(default = 200)]
    pub hide_delay: Prop<u32>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum TopNavMenuEvent {
    #[args(event)]
    OpenChange(bool),
}

/// TopNav dropdown item that opens a popover listing links or actions with optional descriptions and icons.
#[component]
pub fn TopNavMenu(props: TopNavMenuProps, cx: Scope<TopNavMenuEvent>) -> impl IntoElement {
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let ctrl = NavHoverController::new(false);
    let menu_presence = theme::LayerPresence::new(
        move || ctrl.open.get(),
        theme::DURATION_EXIT,
        false,
    );
    let active_mutex = use_context::<TopNavActiveMenu>();
    let menu_id = active_mutex.map(|m| m.alloc()).unwrap_or(0);
    let trigger_ref = element_ref();
    ctrl.track_trigger(trigger_ref);
    let item_refs: Rc<RefCell<Vec<(ElementRef, SharedString)>>> = Rc::new(RefCell::new(Vec::new()));
    let focused_idx = signal(None::<usize>);
    let typing: Rc<RefCell<(String, Option<Instant>)>> = Rc::new(RefCell::new((String::new(), None)));
    let host = cx.__host();

    let prev_open = stored(false);
    effect(move || {
        let now_open = ctrl.open.get();
        if prev_open.replace(now_open) != now_open {
            if now_open {
                if let Some(m) = active_mutex {
                    m.claim(menu_id);
                }
            } else {
                focused_idx.set(None);
                if let Some(m) = active_mutex {
                    m.release(menu_id);
                }
            }
            cx.emit(TopNavMenuEvent::OpenChange(now_open));
        }
    });
    if let Some(m) = active_mutex {
        effect(move || {
            if let Some(other) = m.active.get()
                && other != menu_id
                && ctrl.open.get_untracked()
            {
                ctrl.close_external();
            }
        });
    }

    let render_mode_ctx = use_context::<TopNavRenderContext>().map(|ctx| ctx.0);
    let mobile_shell = use_context::<super::app_shell::MobileShellScope>();
    let is_overlay_mode =
        move || render_mode_ctx.is_none_or(|m| m.get() != TopNavRenderMode::Drawer);
    let close_mobile_drawer = move || {
        if !is_overlay_mode() {
            if let Some(shell) = mobile_shell
                && shell.is_mobile.get_untracked()
            {
                shell.close_mobile_nav();
            }
        }
    };
    ctrl.bind_escape(trigger_ref, is_overlay_mode, None);

    // ArrowDown on focused closed trigger opens menu and focuses first item.
    {
        let open_refs = item_refs.clone();
        effect(move || {
            if ctrl.open.get() || !ctrl.trigger_focused.get() || !is_overlay_mode() {
                return;
            }
            let open_refs = open_refs.clone();
            on_key_with(
                "down",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |_| {
                    ctrl.open_from_click();
                    let open_refs = open_refs.clone();
                    after_answer(move || {
                        let first = open_refs.borrow().first().map(|(n, _)| *n);
                        if let Some(node) = first {
                            focused_idx.set(Some(0));
                            node.focus();
                        }
                    });
                },
            );
        });
    }

    // Keyboard navigation (ArrowUp, ArrowDown, Home, End, typeahead) scoped to focused trigger/menu in overlay mode.
    {
        let nav_refs = item_refs.clone();
        let type_refs = item_refs.clone();
        let type_buf = typing.clone();
        effect(move || {
            if !ctrl.open.get() || !ctrl.has_focus() || !is_overlay_mode() {
                return;
            }
            let focus_at = {
                let refs = nav_refs.clone();
                Rc::new(move |idx: usize| {
                    let list = refs.borrow();
                    if let Some((node, _)) = list.get(idx) {
                        let node = *node;
                        focused_idx.set(Some(idx));
                        after_answer(move || node.focus());
                    }
                })
            };
            for (key, delta) in [("down", 1_isize), ("up", -1_isize)] {
                let refs = nav_refs.clone();
                let focus_at = focus_at.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: true,
                        ..Default::default()
                    },
                    move |_| {
                        let len = refs.borrow().len();
                        if len == 0 {
                            return;
                        }
                        let next = match focused_idx.get_untracked() {
                            Some(cur) => {
                                (cur as isize + delta).rem_euclid(len as isize) as usize
                            }
                            None if delta < 0 => len - 1,
                            None => 0,
                        };
                        focus_at(next);
                    },
                );
            }
            {
                let focus_at = focus_at.clone();
                on_key_with(
                    "home",
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: false,
                        ..Default::default()
                    },
                    move |_| focus_at(0),
                );
            }
            {
                let refs = nav_refs.clone();
                let focus_at = focus_at.clone();
                on_key_with(
                    "end",
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: false,
                        ..Default::default()
                    },
                    move |_| {
                        let len = refs.borrow().len();
                        if len > 0 {
                            focus_at(len - 1);
                        }
                    },
                );
            }
            let refs = type_refs.clone();
            let buf = type_buf.clone();
            let focus_at = focus_at.clone();
            on_key_char(
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    ..Default::default()
                },
                move |chars| {
                    let at = now();
                    for ch in chars.chars() {
                        let query = {
                            let mut st = buf.borrow_mut();
                            if st
                                .1
                                .is_none_or(|last| at.duration_since(last) > Duration::from_millis(1000))
                            {
                                st.0.clear();
                            }
                            st.1 = Some(at);
                            st.0.extend(ch.to_lowercase());
                            if st.0.chars().all(|c| Some(c) == st.0.chars().next()) {
                                ch.to_lowercase().collect::<String>()
                            } else {
                                st.0.clone()
                            }
                        };
                        let list = refs.borrow();
                        let len = list.len();
                        if len == 0 {
                            continue;
                        }
                        let start = focused_idx
                            .get_untracked()
                            .map_or(0, |idx| (idx + 1) % len);
                        for step in 0..len {
                            let idx = (start + step) % len;
                            if list[idx].1.trim_start().to_lowercase().starts_with(&query) {
                                drop(list);
                                focus_at(idx);
                                break;
                            }
                        }
                    }
                },
            );
        });
    }

    let render_items_list = {
        let item_refs = item_refs.clone();
        move || {
            let list = props.items.get();
            let list_len = list.len();
            if let Some(cur) = focused_idx.get_untracked() {
                if list_len == 0 {
                    focused_idx.set(None);
                } else if cur >= list_len {
                    focused_idx.set(Some(list_len - 1));
                }
            }
            item_refs.borrow_mut().clear();
            let mut col = view()
                .role(AccessibilityRole::Menu)
                .label(props.label)
                .min_w(px(280.))
                .p(px(4.))
                .gap(px(4.));
            for (idx, item) in list.into_iter().enumerate() {
                let row_ref = element_ref();
                item_refs.borrow_mut().push((row_ref, item.title.clone()));
                let title = item.title.clone();
                let desc = item.description.clone();
                let icon_node = item.icon.clone();
                let click = item.on_click.clone();
                let href_val = item.href.clone().filter(|s| super::valid_destination(s));
                let close_on_select = item.has_close_on_select.unwrap_or(true);
                let activate_item: Rc<dyn Fn()> = Rc::new(move || {
                    let href_nav = href_val.clone();
                    if let Some(cb) = click.clone() {
                        spawn(async move {
                            let _ = cb.call(()).await;
                            if let Some(url) = href_nav
                                && nsh_core::open_url::check_url(&url).is_ok()
                            {
                                drop(open_url(url.to_string()));
                            }
                            if close_on_select {
                                ctrl.dismiss();
                            }
                            close_mobile_drawer();
                        });
                    } else {
                        if let Some(url) = href_nav
                            && nsh_core::open_url::check_url(&url).is_ok()
                        {
                            drop(open_url(url.to_string()));
                        }
                        if close_on_select {
                            ctrl.dismiss();
                        }
                        close_mobile_drawer();
                    }
                });
                let activate_press = activate_item.clone();
                let activate_key = activate_item.clone();
                let is_stop = move || {
                    if !is_overlay_mode() {
                        true
                    } else {
                        focused_idx
                            .get()
                            .filter(|&i| i < list_len)
                            .unwrap_or(0)
                            == idx
                    }
                };
                let row = interaction::interactive_chrome(
                    view()
                        .element_ref(&row_ref)
                        .role(AccessibilityRole::Menuitem)
                        .label(title.clone())
                        .focusable(is_stop)
                        .__link_href(item.href.filter(|s| super::valid_destination(s)))
                        .w_full()
                        .style_with(|s| {
                            theme::transition_colors(
                                inline_row(s, effective_rtl()),
                                theme::MotionSpec::FAST,
                            )
                        })
                        .items_start()
                        .gap(px(12.))
                        .p(px(12.))
                        .rounded(theme::radius_element)
                        .no_underline()
                        .on_focus(move || focused_idx.set(Some(idx)))
                        .capture_keys(interaction::disabled_activation_key_capture())
                        .on_key_down(move |ev: &nsh_core::KeyEvent| {
                            if !ev.repeat
                                && matches!(ev.key.as_ref(), "Enter" | " " | "Spacebar")
                            {
                                activate_key();
                            }
                        })
                        .on_press(move || activate_press())
                        .child(icon_node.map(|ic| {
                            theme::enable_icon_foreground_inheritance();
                            view()
                                .size(px(40.))
                                .min_w(px(40.))
                                .min_h(px(40.))
                                .flex_shrink_0()
                                .rounded(theme::radius_element)
                                .bg(theme::neutral)
                                .text_color(theme::secondary_foreground)
                                .items_center()
                                .justify_center()
                                .child(super::icon::render_icon(
                                    &ic,
                                    host,
                                    format!("item-{idx}"),
                                    px(20.),
                                ))
                        }))
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(2.))
                                .child(
                                    text(title)
                                        .text_size(px(14.))
                                        .line_height(LineHeight::Points(px(20.)))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::foreground),
                                )
                                .child(desc.map(|d| {
                                    text(d)
                                        .text_size(px(12.))
                                        .line_height(LineHeight::Points(px(16.)))
                                        .text_color(theme::secondary_foreground)
                                })),
                        ),
                    || true,
                    interaction::transparent_fill,
                    InteractiveChromeOptions {
                        overlay: true,
                        press_scale: false,
                        focus_ring: FocusRingTone::Accent,
                    },
                );
                col = col.child(row);
            }
            col
        }
    };

    let kb_refs = item_refs.clone();
    let trigger_toggle = move |press: &PressEvent| {
        let opened = ctrl.toggle_from_click();
        if opened && press.clicks == 0 && is_overlay_mode() {
            let kb_refs = kb_refs.clone();
            after_answer(move || {
                let first = kb_refs.borrow().first().map(|(n, _)| *n);
                if let Some(node) = first {
                    focused_idx.set(Some(0));
                    node.focus();
                }
            });
        }
    };

    dynamic(move || {
        let trigger_toggle = trigger_toggle.clone();
        if !is_overlay_mode() {
            let render_items = render_items_list.clone();
            return view()
                .w_full()
                .child(super::media_theme::restore_media_theme_scope(
                    outer_media,
                    move || {
                        render_nav_dropdown_trigger(
                            trigger_ref,
                            props.label,
                            ctrl,
                            true,
                            trigger_toggle,
                        )
                    },
                ))
                .child(when(move || ctrl.open.get(), move || {
                    let render_items = render_items.clone();
                    view().ps(px(12.)).child(dynamic(render_items))
                }))
                .into_element();
        }
        view()
            .self_start()
            .on_mouse_enter(move |_: &MouseEvent| {
                ctrl.on_trigger_enter(u64::from(props.delay.get_untracked()), None);
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                ctrl.on_trigger_leave(u64::from(props.hide_delay.get_untracked()));
            })
            .child(super::media_theme::restore_media_theme_scope(
                outer_media,
                move || {
                    render_nav_dropdown_trigger(
                        trigger_ref,
                        props.label,
                        ctrl,
                        true,
                        trigger_toggle,
                    )
                },
            ))
            .child(when(move || menu_presence.rendered.get(), {
                let render_items = render_items_list.clone();
                move || {
                    let closing = move || menu_presence.rendered.get() && !ctrl.open.get();
                    let render_items = render_items.clone();
                    super::anchored_overlay::AnchoredOverlay::new(
                        super::anchored_overlay::AnchorSource::Node(trigger_ref),
                        closing,
                    )
                        .placement(Placement::Bottom)
                        .align(Align::Start)
                        .offset(px(4.))
                        .margin(px(8.))
                        .build()
                        .role(AccessibilityRole::None)
                        .on_cancel(move || {
                            ctrl.dismiss();
                            after_answer(move || trigger_ref.focus());
                        })
                        .on_press_outside(move |_: &Point<Points>| ctrl.dismiss())
                        .child(super::table::layer_content(move || {
                            let render_items = render_items.clone();
                            let panel_ref = element_ref();
                            ctrl.track_panel(panel_ref);
                            view()
                                .element_ref(&panel_ref)
                                .rounded(theme::radius_container)
                                .border(px(1.))
                                .border_color(theme::portal_border)
                                .bg(theme::surface)
                                .text_color(theme::portal_foreground)
                                .shadow_lg()
                                .style_with(move |s| {
                                    theme::layer_enter_style(
                                        s,
                                        menu_presence.entered.get(),
                                        theme::LayerMotionPlacement::Below,
                                        effective_rtl(),
                                    )
                                })
                                .on_mouse_enter(move |_: &MouseEvent| ctrl.on_panel_enter())
                                .on_mouse_leave(move |_: &MouseEvent| {
                                    ctrl.on_panel_leave(u64::from(props.hide_delay.get_untracked()));
                                })
                                .child(dynamic(render_items))
                        }))
                }
            }))
            .into_element()
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavMegaMenuProps {
    pub label: Prop<SharedString>,
    pub items: Prop<Option<NodeContent>>,
    pub featured: Prop<Option<NodeContent>>,
    #[prop(default = 150)]
    pub delay: Prop<u32>,
    #[prop(default = 250)]
    pub hide_delay: Prop<u32>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum TopNavMegaMenuEvent {
    #[args(event)]
    OpenChange(bool),
}

/// TopNav trigger opening a wide multi-column mega menu popover with an optional featured card panel.
#[component]
pub fn TopNavMegaMenu(
    props: TopNavMegaMenuProps,
    cx: Scope<TopNavMegaMenuEvent>,
) -> impl IntoElement {
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    let ctrl = NavHoverController::new(false);
    let mega_presence = theme::LayerPresence::new(
        move || ctrl.open.get(),
        theme::DURATION_EXIT,
        false,
    );
    provide_context(TopNavMegaClose(Rc::new(move || ctrl.dismiss())));
    let active_mutex = use_context::<TopNavActiveMenu>();
    let menu_id = active_mutex.map(|m| m.alloc()).unwrap_or(0);
    let trigger_ref = element_ref();
    ctrl.track_trigger(trigger_ref);
    let host = cx.__host();

    let prev_open = stored(false);
    effect(move || {
        let now_open = ctrl.open.get();
        if prev_open.replace(now_open) != now_open {
            if now_open {
                if let Some(m) = active_mutex {
                    m.claim(menu_id);
                }
            } else if let Some(m) = active_mutex {
                m.release(menu_id);
            }
            cx.emit(TopNavMegaMenuEvent::OpenChange(now_open));
        }
    });
    if let Some(m) = active_mutex {
        effect(move || {
            if let Some(other) = m.active.get()
                && other != menu_id
                && ctrl.open.get_untracked()
            {
                ctrl.close_external();
            }
        });
    }

    // Issue #108: Escape closes an open mega menu even while focus remains on the trigger (overlay mode only).
    let render_mode_ctx = use_context::<TopNavRenderContext>().map(|ctx| ctx.0);
    let is_overlay_mode =
        move || render_mode_ctx.is_none_or(|m| m.get() != TopNavRenderMode::Drawer);
    ctrl.bind_escape(trigger_ref, is_overlay_mode, None);

    provide_context(TopNavMegaClose(Rc::new(move || ctrl.dismiss())));

    let trigger_toggle = move |_: &PressEvent| {
        ctrl.toggle_from_click();
    };

    let mega_panel_spec =
        theme::MotionSpec::new(theme::DURATION_MEDIUM_MIN, theme::EASE_STANDARD);

    dynamic(move || {
        if !is_overlay_mode() {
            return view()
                .w_full()
                .child(super::media_theme::restore_media_theme_scope(
                    outer_media,
                    move || {
                        render_nav_dropdown_trigger(
                            trigger_ref,
                            props.label,
                            ctrl,
                            false,
                            trigger_toggle,
                        )
                    },
                ))
                .child(when(
                    move || ctrl.open.get(),
                    move || {
                        view()
                            .ps(px(12.))
                            .gap(px(4.))
                            .child(dynamic(move || {
                                props.items.get().map(|c| c.render(host, "items"))
                            }))
                            .child(when(
                                move || props.featured.get().is_some(),
                                move || {
                                    view()
                                        .mt(px(4.))
                                        .rounded(theme::radius_container)
                                        .bg(muted_surface_bg)
                                        .overflow_hidden()
                                        .child(dynamic(move || {
                                            props.featured.get().map(|c| c.render(host, "featured"))
                                        }))
                                },
                            ))
                    },
                ))
                .into_element();
        }
        view()
            .self_start()
            .on_mouse_enter(move |_: &MouseEvent| {
                ctrl.on_trigger_enter(u64::from(props.delay.get_untracked()), None);
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                ctrl.on_trigger_leave(u64::from(props.hide_delay.get_untracked()));
            })
            .child(super::media_theme::restore_media_theme_scope(
                outer_media,
                move || {
                    render_nav_dropdown_trigger(
                        trigger_ref,
                        props.label,
                        ctrl,
                        false,
                        trigger_toggle,
                    )
                },
            ))
            .child(when(
                move || mega_presence.rendered.get(),
                move || {
                    let closing = move || mega_presence.rendered.get() && !ctrl.open.get();
                    super::anchored_overlay::AnchoredOverlay::new(
                        super::anchored_overlay::AnchorSource::Node(trigger_ref),
                        closing,
                    )
                        .placement(Placement::Bottom)
                        .align(Align::Start)
                        .offset(px(4.))
                        .margin(px(8.))
                        .build()
                        .role(AccessibilityRole::Group)
                        .label(props.label)
                        .on_cancel(move || {
                            ctrl.dismiss();
                            after_answer(move || trigger_ref.focus());
                        })
                        .on_press_outside(move |_: &Point<Points>| ctrl.dismiss())
                        .child(super::table::layer_content(move || {
                            provide_context(TopNavMegaClose(Rc::new(move || ctrl.dismiss())));
                            let max_panel_w = move || {
                                let vw = window().width.0;
                                if vw > 0.0 {
                                    px((vw - 16.0).max(320.0).min(960.0))
                                } else {
                                    px(960.0)
                                }
                            };
                            let panel_ref = element_ref();
                            ctrl.track_panel(panel_ref);
                            view()
                                .element_ref(&panel_ref)
                                .flex_col()
                                .max_h(move || px((window().height.0 - 16.0).max(120.0)))
                                .rounded(theme::radius_container)
                                .border(px(0.))
                                .border_t(px(1.))
                                .border_color(theme::border)
                                .bg(theme::background_popover())
                                .text_color(theme::portal_foreground)
                                .overflow_hidden()
                                .style_with(move |s| {
                                    let s = ButtonElevation::Low.style(s);
                                    if reduce_motion() {
                                        s.transition_none()
                                            .opacity(if mega_presence.entered.get() { 1.0 } else { 0.0 })
                                            .translate_y(px(0.0))
                                    } else {
                                        theme::transition_surface(s, mega_panel_spec)
                                            .opacity(if mega_presence.entered.get() { 1.0 } else { 0.0 })
                                            .translate_y(px(if mega_presence.entered.get() { 0.0 } else { -4.0 }))
                                    }
                                })
                                .on_mouse_enter(move |_: &MouseEvent| ctrl.on_panel_enter())
                                .on_mouse_leave(move |_: &MouseEvent| {
                                    ctrl.on_panel_leave(u64::from(props.hide_delay.get_untracked()));
                                })
                                .child(
                                    scroll()
                                        .min_h(px(0.))
                                        .max_h(move || px((window().height.0 - 16.0).max(120.0)))
                                        .child(
                                            view()
                                                .style_with(|s| inline_row(s, effective_rtl()))
                                                .flex_wrap()
                                                .p(px(12.))
                                                .gap(px(24.))
                                                .min_w(px(360.))
                                                .max_w(max_panel_w)
                                                .child(
                                                    view().flex_1().min_w(px(300.)).child(
                                                        crate::grid()
                                                            .columns(GridColumns::Fixed(2))
                                                            .gap(SpacingStep::from(2.0))
                                                            .child(dynamic(move || {
                                                                props
                                                                    .items
                                                                    .get()
                                                                    .map(|c| c.render(host, "items"))
                                                            })),
                                                    ),
                                                )
                                                .child(when(
                                                    move || props.featured.get().is_some(),
                                                    move || {
                                                        view()
                                                            .w(px(240.))
                                                            .rounded(theme::radius_container)
                                                            .bg(muted_surface_bg)
                                                            .overflow_hidden()
                                                            .child(dynamic(move || {
                                                                props.featured.get().map(|c| {
                                                                    c.render(host, "featured")
                                                                })
                                                            }))
                                                    },
                                                )),
                                        ),
                                )
                        }))
                },
            ))
            .into_element()
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavMegaMenuItemProps {
    pub title: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    pub icon: Prop<Option<NodeContent>>,
    pub href: Prop<Option<SharedString>>,
    #[prop(rename = "onClick")]
    pub on_click: Prop<Option<SyncCallbackProp<()>>>,
    #[prop(default = true)]
    pub has_close_on_select: Prop<bool>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
}

/// Individual navigation item rendered inside a TopNavMegaMenu items slot.
#[component]
pub fn TopNavMegaMenuItem(
    props: TopNavMegaMenuItemProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    super::link::provide_link_render_host(host);
    let close_ctx = use_context::<TopNavMegaClose>();
    let render_mode_ctx = use_context::<TopNavRenderContext>().map(|ctx| ctx.0);
    let in_drawer = move || render_mode_ctx.is_some_and(|m| m.get() == TopNavRenderMode::Drawer);
    let mobile_shell = use_context::<super::app_shell::MobileShellScope>();
    let close_mobile_drawer = move || {
        if in_drawer()
            && let Some(shell) = mobile_shell
            && shell.is_mobile.get_untracked()
        {
            shell.close_mobile_nav();
        }
    };
    let activate_item = {
        let close_ctx = close_ctx.clone();
        move |navigate_href: Option<SharedString>| {
            let should_close = props.has_close_on_select.get_untracked();
            let close_fn = close_ctx.clone();
            if let Some(cb) = props.on_click.get_untracked() {
                spawn(async move {
                    let _ = cb.call(()).await;
                    if let Some(url) = navigate_href
                        && nsh_core::open_url::check_url(&url).is_ok()
                    {
                        drop(open_url(url.to_string()));
                    }
                    if should_close && let Some(TopNavMegaClose(close)) = close_fn {
                        close();
                    }
                    close_mobile_drawer();
                });
            } else {
                if let Some(url) = navigate_href
                    && nsh_core::open_url::check_url(&url).is_ok()
                {
                    drop(open_url(url.to_string()));
                }
                if should_close && let Some(TopNavMegaClose(close)) = close_fn {
                    close();
                }
                close_mobile_drawer();
            }
        }
    };

    let body = move || {
        interaction::interactive_chrome(
            view()
                .w_full()
                .style_with(|s| {
                    theme::transition_colors(inline_row(s, effective_rtl()), theme::MotionSpec::FAST)
                })
                .items_start()
                .gap(px(12.))
                .p(px(12.))
                .rounded(theme::radius_element)
                .child(dynamic(move || {
                    props.icon.get().map(|ic| {
                        theme::enable_icon_foreground_inheritance();
                        view()
                            .size(px(40.))
                            .min_w(px(40.))
                            .min_h(px(40.))
                            .flex_shrink_0()
                            .rounded(theme::radius_element)
                            .bg(theme::neutral)
                            .text_color(theme::secondary_foreground)
                            .items_center()
                            .justify_center()
                            .child(super::icon::render_icon(&ic, host, "icon", px(20.)))
                    })
                }))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(
                            text(props.title)
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::foreground),
                        )
                        .child(when(
                            move || props.description.get().is_some(),
                            move || {
                                text(move || props.description.get().unwrap_or_default())
                                    .text_size(px(12.))
                                    .line_height(LineHeight::Points(px(16.)))
                                    .text_color(theme::secondary_foreground)
                            },
                        )),
                ),
            || true,
            interaction::transparent_fill,
            InteractiveChromeOptions {
                overlay: true,
                press_scale: false,
                focus_ring: FocusRingTone::Accent,
            },
        )
    };

    super::link::provide_link_render_host(host);
    dynamic(move || {
        if let Some(href) = props.href.get().filter(|s| super::valid_destination(s)) {
            let on_link_activate = activate_item.clone();
            if let Some(renderer) = super::nav_menu::custom_link_renderer(props.link_as.get()) {
                return view()
                    .relative()
                    .w_full()
                    .child(body())
                    .child(super::nav_menu::render_custom_link_overlay(
                        super::nav_menu::CustomLinkOverlay {
                            renderer,
                            host,
                            key: format!("mega-item-link:{host}"),
                            href,
                            label: Some(props.title.get()),
                            target: None,
                            rel: None,
                            is_external_link: false,
                            tooltip: None,
                            min_height: 56.,
                            click_handler: None,
                            on_activate: Some(Rc::new(move || on_link_activate(None))),
                            current: None,
                        },
                    ))
                    .into_element();
            }
            return crate::link(NodeContent::new(body))
                .href(Some(LinkDestination::Path(href)))
                .link_as(props.link_as)
                .has_underline(false)
                .on_click(move |_| on_link_activate(None))
                .into_element();
        }
        let on_btn_activate = activate_item.clone();
        interaction::interactive_cursor(
            view()
                .w_full()
                .focusable(true)
                .role(AccessibilityRole::Button)
                .label(props.title)
                .rounded(theme::radius_element)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_press(move || on_btn_activate(None))
                .child(body()),
            || true,
        )
        .into_element()
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavMegaMenuFeaturedCardProps {
    pub title: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    pub image: Prop<Option<ImageSrc>>,
    pub image_alt: Prop<Option<SharedString>>,
    pub link_label: Prop<Option<SharedString>>,
    pub link_href: Prop<Option<SharedString>>,
    pub children: Prop<Option<NodeContent>>,
}

/// Promotional card intended for the TopNavMegaMenu featured slot.
#[component]
pub fn TopNavMegaMenuFeaturedCard(
    props: TopNavMegaMenuFeaturedCardProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    super::link::provide_link_render_host(host);
    let close_ctx = use_context::<TopNavMegaClose>();
    view()
        .bg(AdaptiveColor::TRANSPARENT)
        .child(when(
            move || props.image.get().is_some(),
            move || {
                dynamic(move || {
                    props.image.get().map(|src| {
                        let alt = props.image_alt.get().unwrap_or_default();
                        image(src)
                            .w_full()
                            .h(px(140.))
                            .object_fit(ResizeMode::Cover)
                            .accessibility_elements_hidden(alt.trim().is_empty())
                            .label(alt)
                    })
                })
            },
        ))
        .child(
            view()
                .p(px(16.))
                .gap(px(8.))
                .child(
                    text(props.title)
                        .text_size(px(14.))
                        .line_height(LineHeight::Points(px(20.)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground),
                )
                .child(when(
                    move || props.description.get().is_some(),
                    move || {
                        text(move || props.description.get().unwrap_or_default())
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(16.)))
                            .text_color(theme::secondary_foreground)
                    },
                ))
                .child(when(
                    move || {
                        props.link_label.get().is_some()
                            && props
                                .link_href
                                .get()
                                .is_some_and(|h| super::valid_destination(&h))
                    },
                    move || {
                        let close_fn = close_ctx.clone();
                        let cta_visual = move || {
                            view()
                                .style_with(|s| inline_row(s, effective_rtl()))
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    text(move || props.link_label.get().unwrap_or_default())
                                        .text_size(px(12.))
                                        .line_height(LineHeight::Points(px(16.)))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_accent),
                                )
                                .child(
                                    text("→")
                                        .text_size(px(12.))
                                        .line_height(LineHeight::Points(px(16.)))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_accent)
                                        .style_when(effective_rtl, |s| s.scale_x(-1.0)),
                                )
                        };
                        dynamic(move || {
                            let Some(href) = props
                                .link_href
                                .get()
                                .filter(|h| super::valid_destination(h))
                            else {
                                return view().into_element();
                            };
                            let close_for_link = close_fn.clone();
                            if let Some(renderer) = super::nav_menu::custom_link_renderer(None) {
                                return view()
                                    .relative()
                                    .self_start()
                                    .child(cta_visual())
                                    .child(super::nav_menu::render_custom_link_overlay(
                                        super::nav_menu::CustomLinkOverlay {
                                            renderer,
                                            host,
                                            key: format!("mega-card-link:{host}"),
                                            href,
                                            label: props.link_label.get(),
                                            target: None,
                                            rel: None,
                                            is_external_link: false,
                                            tooltip: None,
                                            min_height: 20.,
                                            click_handler: None,
                                            on_activate: Some(Rc::new(move || {
                                                if let Some(TopNavMegaClose(close)) =
                                                    &close_for_link
                                                {
                                                    close();
                                                }
                                            })),
                                            current: None,
                                        },
                                    ))
                                    .into_element();
                            }
                            crate::link(NodeContent::new(cta_visual))
                                .label(move || Some(props.link_label.get().unwrap_or_default()))
                                .href(Some(LinkDestination::Path(href)))
                                .text_type(LinkTextType::Builtin(TextType::Supporting))
                                .has_underline(false)
                                .on_click(move |_| {
                                    if let Some(TopNavMegaClose(close)) = &close_for_link {
                                        close();
                                    }
                                })
                                .into_element()
                        })
                    },
                ))
                .child(dynamic(move || {
                    props
                        .children
                        .get()
                        .map(|c| c.render(host, "children"))
                })),
        )
}
