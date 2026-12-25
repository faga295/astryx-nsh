//! Controlled navigation strips and panel tabs.
use super::{
    collection_focus::{CollectionFocus, bind, reveal},
    field::{effective_rtl, inline_row, local},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
    menu_surface::{MenuRow, MenuSurfaceContext},
};
use crate::{
    ButtonClickEvent, ButtonClickHandler, IconColor, IconSize, LinkComponentType,
    NodeContent, SyncCallbackProp, theme,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, Checked, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropEnum, PropError, TsTypes},
    prelude::*,
};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum TabListSize {
    Sm,
    #[default]
    Md,
    Lg,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum TabListLayout {
    #[default]
    Hug,
    Fill,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum TabListOverflow {
    #[default]
    Auto,
    Scroll,
    Visible,
}
#[derive(Debug, Clone, Copy, PartialEq, PropEnum)]
pub enum TabListPattern {
    Nav,
    Tabs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabListEdge {
    #[default]
    Padded,
    Outset,
    #[prop(rename = "outsetStart")]
    OutsetStart,
    #[prop(rename = "outsetEnd")]
    OutsetEnd,
    Bleed,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabListProps {
    /// Currently selected tab or menu option.
    pub value: Prop<SharedString>,
    /// Target height, from 28 to 36 points.
    #[prop(default)]
    pub size: Prop<TabListSize>,
    /// Size tabs to their content or share the available width.
    #[prop(default)]
    pub layout: Prop<TabListLayout>,
    /// Draw a divider beneath the strip.
    #[prop(default)]
    pub has_divider: Prop<bool>,
    /// Horizontal edge treatment superseding deprecated `isFullBleed`.
    pub edge: Prop<Option<TabListEdge>>,
    /// Extend the strip into the enclosing Astryx container padding.
    #[prop(default)]
    pub is_full_bleed: Prop<bool>,
    /// Use tablist for panel selection. Navigation is the default.
    pub role: Prop<Option<AccessibilityRole>>,
    /// Scroll horizontally by default or allow visible overflow.
    #[prop(default)]
    pub overflow: Prop<TabListOverflow>,
    /// Accessible name of the strip.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Caller-supplied element id(s) describing the tablist (forwarded to `role="tablist"`).
    pub aria_describedby: Prop<Option<SharedString>>,
    /// Caller-supplied accessible description forwarded to `role="tablist"`.
    pub aria_description: Prop<Option<SharedString>>,
    /// Request a new controlled value after activation.
    #[prop(rename = "onChange")]
    pub change_handler: Prop<TabChangeHandler>,
    /// Tab and TabMenu elements.
    pub children: Prop<Children>,
}
/// Callback for the controlled tab value. Native builders may attach it after construction.
#[derive(Debug, Clone, PartialEq)]
pub struct TabChangeHandler(SyncCallbackProp<SharedString>);

impl Default for TabChangeHandler {
    fn default() -> Self {
        Self(SyncCallbackProp::new(|_| ()))
    }
}
impl JsValue for TabChangeHandler {
    fn ts_type(_: &mut TsTypes) -> String {
        "(value: string) => void".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        SyncCallbackProp::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(h)
    }
}
impl TabChangeHandler {
    fn notify(&self, value: SharedString) {
        let reply = self.0.call(value);
        spawn(async move {
            if let Err(err) = reply.await {
                eprintln!("TabList onChange: {err}");
            }
        });
    }
}

#[derive(Clone)]
pub struct TabListContextValue {
    pub value: Prop<SharedString>,
    pub size: Prop<TabListSize>,
    pub layout: Prop<TabListLayout>,
    pub pattern: Memo<TabListPattern>,
    has_divider: Prop<bool>,
    change: Prop<TabChangeHandler>,
    focus: CollectionFocus,
    scrolling: Memo<bool>,
    open_tab_menu_trigger: Signal<Option<ElementRef>>,
    suppress_menu_restore: Signal<bool>,
    last_pointer_down: Stored<bool>,
}
impl TabListContextValue {
    pub fn on_change(&self, value: impl Into<SharedString>) {
        self.change.get_untracked().notify(value.into());
    }

    fn stop(&self, selected: Memo<bool>, disabled: Memo<bool>) -> ElementRef {
        let node = self.focus.register(selected, disabled);
        let scroll = self.scrolling;
        effect(move || {
            if scroll.get() && selected.get() {
                after_answer(move || reveal(node));
            }
        });
        node
    }

    fn focus_clicked(&self, node: ElementRef) {
        self.focus.take(node);
        // On Web, clicking a previously non-tab-stop tab flips focusable false -> true;
        // deferring focus until after_answer ensures tabIndex="0" is applied first.
        after_answer(move || {
            node.focus();
            reveal(node);
        });
    }

    fn surface_view(
        &self,
        base: View,
        selected: Memo<bool>,
        disabled: impl Fn() -> bool + Copy + 'static,
    ) -> View {
        let (size, layout, has_divider) = (self.size, self.layout, self.has_divider);
        let enabled = move || !disabled();
        theme::enable_icon_foreground_inheritance();
        interaction::interactive_chrome(
            base
                .relative()
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_center()
                .justify_center()
                .gap(px(4.))
                .flex_shrink_0()
                .style_when(move || layout.get() == TabListLayout::Fill, |s| s.flex_1())
                .px(px(12.))
                .h(move || {
                    px(match size.get() {
                        TabListSize::Sm => 28.,
                        TabListSize::Md => 32.,
                        TabListSize::Lg => 36.,
                    })
                })
                .rounded(theme::radius_element)
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)))
                .no_underline()
                .project_data("disabled", disabled)
                .style_with(move |s| {
                    let s = if reduce_motion() {
                        s.transition_none()
                    } else {
                        theme::transition_colors(s, theme::MotionSpec::FAST)
                    };
                    let s = if disabled() {
                        s.opacity(0.5).text_color(theme::text_disabled())
                    } else if selected.get() {
                        s.text_color(theme::foreground())
                            .font_weight(FontWeight::SEMIBOLD)
                    } else {
                        s.text_color(theme::secondary_foreground())
                            .font_weight(FontWeight::NORMAL)
                    };
                    s
                })
                .child(
                    view()
                        .test_id("tab-indicator")
                        .absolute()
                        .left(px(12.))
                        .right(px(12.))
                        .bottom(move || px(if has_divider.get() { -5. } else { -1. }))
                        .h(px(2.))
                        .rounded_full()
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                        .style_with(move |s| {
                            let on = selected.get();
                            let s = if reduce_motion() {
                                theme::transition_opacity(s, theme::MotionSpec::REDUCED_FADE)
                            } else {
                                theme::transition_surface(s, theme::MotionSpec::FAST)
                            };
                            s
                                .bg(if on {
                                    theme::accent()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                })
                                .opacity(if on { 1.0 } else { 0.0 })
                        }),
                ),
            enabled,
            interaction::transparent_fill,
            InteractiveChromeOptions {
                overlay: true,
                press_scale: false,
                focus_ring: FocusRingTone::Accent,
            },
        )
    }

    fn surface(
        &self,
        node: ElementRef,
        selected: Memo<bool>,
        disabled: impl Fn() -> bool + Copy + 'static,
    ) -> View {
        let open_trigger = self.open_tab_menu_trigger;
        let suppress = self.suppress_menu_restore;
        let pointer_down = self.last_pointer_down;
        self.surface_view(
            self.focus.row(node).on_press_down(move |_: &PressEvent| {
                pointer_down.replace(true);
                after_answer(move || {
                    pointer_down.replace(false);
                });
                if !disabled() && open_trigger.get_untracked().is_some_and(|t| t != node) {
                    suppress.set(true);
                }
            }),
            selected,
            disabled,
        )
    }
}
pub fn use_tab_list_context() -> TabListContextValue {
    use_context().expect("Tab and TabMenu must be inside a TabList")
}

/// A controlled strip of navigation items or panel tabs.
#[component]
pub fn TabList(props: TabListProps) -> impl IntoElement {
    let focus = CollectionFocus::new();
    let pattern = computed(move || {
        if props.role.get() == Some(AccessibilityRole::Tablist) {
            TabListPattern::Tabs
        } else {
            TabListPattern::Nav
        }
    });
    let scrolling = computed(move || props.overflow.get() != TabListOverflow::Visible);
    let open_tab_menu_trigger = signal(None::<ElementRef>);
    let suppress_menu_restore = signal(false);
    let last_pointer_down = stored(false);
    let in_toolbar = use_context::<super::action_group::ActionGroup>()
        .is_some_and(|group| group.reaches_disabled);
    let hint_visible = signal(false);
    let prev_focused = stored(None::<ElementRef>);
    provide_context(TabListContextValue {
        value: props.value,
        size: props.size,
        layout: props.layout,
        pattern,
        has_divider: props.has_divider,
        change: props.change_handler,
        focus: focus.clone(),
        scrolling,
        open_tab_menu_trigger,
        suppress_menu_restore,
        last_pointer_down,
    });
    if in_toolbar {
        let hint_focus = focus.clone();
        effect(move || {
            let curr = hint_focus.focused.get();
            let prev = prev_focused.replace(curr);
            if prev.is_none() && curr.is_some() && !last_pointer_down.get() {
                hint_visible.set(true);
            } else if curr.is_none() {
                hint_visible.set(false);
            }
        });
        effect(move || {
            if hint_visible.get() {
                on_key_with(
                    "escape",
                    KeyOptions {
                        when: nsh_core::keymap::When::NotEditing,
                        repeat: false,
                        ..Default::default()
                    },
                    move |_| {
                        if open_tab_menu_trigger.get_untracked().is_none() {
                            hint_visible.set(false);
                        }
                    },
                );
            }
        });
    }
    let group = focus.clone();
    effect(move || {
        if group.focused.get().is_none() {
            return;
        }
        let rtl = effective_rtl();
        for (key, step) in [
            ("home", "home"),
            ("end", "end"),
            ("left", if rtl { "next" } else { "previous" }),
            ("right", if rtl { "previous" } else { "next" }),
            ("up", "previous"),
            ("down", "next"),
        ] {
            if matches!(key, "up" | "down") && pattern.get() == TabListPattern::Tabs {
                continue;
            }
            let group = group.clone();
            bind(key, move || {
                let rows = group.enabled();
                let Some(at) = rows
                    .iter()
                    .position(|s| Some(*s) == group.focused.get_untracked())
                else {
                    return;
                };
                let len = rows.len();
                let next_idx = match step {
                    "home" => 0,
                    "end" => len - 1,
                    "previous" => (at + len - 1) % len,
                    _ => (at + 1) % len,
                };
                let target = rows[next_idx];
                group.take(target);
                target.focus();
                after_answer(move || {
                    target.focus();
                    reveal(target);
                });
            });
        }
    });
    let padding = use_context::<super::list::ListContainerPadding>();
    let resolved_edge = computed(move || {
        props.edge.get().unwrap_or(if props.is_full_bleed.get() {
            TabListEdge::Bleed
        } else {
            TabListEdge::Padded
        })
    });
    let bleed = move |start: bool| {
        if resolved_edge.get() == TabListEdge::Bleed {
            padding.map_or(px(0.), |p| p.inline(start))
        } else {
            px(0.)
        }
    };
    let edge_margin = move |start: bool| match resolved_edge.get() {
        TabListEdge::Bleed => -bleed(start),
        TabListEdge::Outset if props.layout.get() != TabListLayout::Fill => px(-12.),
        TabListEdge::OutsetStart if start && props.layout.get() != TabListLayout::Fill => px(-12.),
        TabListEdge::OutsetEnd if !start && props.layout.get() != TabListLayout::Fill => px(-12.),
        _ => px(0.),
    };
    let viewport = element_ref();
    let width = signal(0.);
    let content_width = signal(0.);
    let offset = signal(0.);
    let strip = move || {
        view()
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .ps(move || px((bleed(true).0 - 12.).max(0.)))
            .pe(move || px((bleed(false).0 - 12.).max(0.)))
            .pb(move || px(if props.has_divider.get() { 4. } else { 0. }))
            .min_w(relative(1.))
            .on_layout(move |b: &Bounds<Points>| content_width.set(b.size.width.0))
            .child(props.children)
    };
    let arrow = move |is_right: bool| {
        when(
            move || {
                scrolling.get()
                    && if is_right {
                        offset.get() + width.get() + 1. < content_width.get()
                    } else {
                        offset.get() > 1.
                    }
            },
            move || {
                let arrow_size = move || {
                    px(match props.size.get() {
                        TabListSize::Sm => 28.,
                        TabListSize::Md => 32.,
                        TabListSize::Lg => 36.,
                    })
                };
                let scroll_delta = move || {
                    let step = 0.8 * width.get();
                    if is_right { step } else { -step }
                };
                view()
                    .absolute()
                    .style_with(move |s| {
                        if is_right {
                            s.right(px(0.))
                        } else {
                            s.left(px(0.))
                        }
                    })
                    .top(px(0.))
                    .bottom(move || px(if props.has_divider.get() { 4. } else { 0. }))
                    .items_center()
                    .justify_center()
                    .child(interaction::interactive_chrome(
                        view()
                            .size(arrow_size)
                            .rounded_full()
                            .bg(theme::surface)
                            .border(px(1.))
                            .border_color(theme::border)
                            .shadow_sm()
                            .items_center()
                            .justify_center()
                            .text_color(theme::foreground)
                            .role(AccessibilityRole::Button)
                            .focusable(false)
                            .accessibility_elements_hidden(true)
                            .label(if is_right {
                                local("Scroll right", "向右滚动")
                            } else {
                                local("Scroll left", "向左滚动")
                            })
                            .on_press(move || {
                                let max_x = (content_width.get_untracked() - width.get_untracked())
                                    .max(0.);
                                let target_x = (offset.get_untracked() + scroll_delta())
                                    .clamp(0., max_x);
                                viewport.scroll_to(
                                    nsh_core::geometry::point(px(target_x), px(0.)),
                                    !reduce_motion(),
                                )
                            })
                            .child(
                                crate::icon(if is_right {
                                    "chevronRight"
                                } else {
                                    "chevronLeft"
                                })
                                .size(IconSize::Sm)
                                .color(IconColor::Inherit),
                            ),
                        || true,
                        theme::surface,
                        InteractiveChromeOptions::default(),
                    ))
            },
        )
    };
    let root_ref = element_ref();
    let tablist_description = move || {
        let mut parts = Vec::new();
        if let Some(desc) = props.aria_description.get().filter(|s| !s.trim().is_empty()) {
            parts.push(desc.to_string());
        }
        if let Some(desc_id) = props.aria_describedby.get().filter(|s| !s.trim().is_empty()) {
            parts.push(desc_id.to_string());
        }
        (!parts.is_empty()).then(|| SharedString::from(parts.join(" ")))
    };
    view()
        .element_ref(&root_ref)
        .relative()
        .ms(move || edge_margin(true))
        .me(move || edge_margin(false))
        .min_w(px(0.))
        .border_b(move || px(if props.has_divider.get() { 1. } else { 0. }))
        .border_color(theme::border)
        .role(move || props.role.get().unwrap_or(AccessibilityRole::Navigation))
        .optional_label(props.accessibility_label)
        .optional_accessibility_description(move || {
            (pattern.get() == TabListPattern::Tabs)
                .then(tablist_description)
                .flatten()
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            width.set(bounds.size.width.0);
            if scrolling.get_untracked() {
                let group = focus.clone();
                after_answer(move || group.reveal_selected());
            }
        })
        .child(dynamic(move || {
            if scrolling.get() {
                scroll()
                    .horizontal()
                    .focusable(false)
                    .element_ref(&viewport)
                    .mask_linear(deg(90.), move || {
                        let w = width.get();
                        if w <= 0. || content_width.get() <= w + 1. {
                            return Vec::new();
                        }
                        let fade = (16. / w).min(0.5);
                        let left = offset.get() > 1.;
                        let right = offset.get() + w + 1. < content_width.get();
                        vec![
                            (
                                if left { transparent_black() } else { black() },
                                percentage(0.),
                            )
                                .into(),
                            (black(), percentage(fade)).into(),
                            (black(), percentage(1. - fade)).into(),
                            (
                                if right { transparent_black() } else { black() },
                                percentage(1.),
                            )
                                .into(),
                        ]
                    })
                    .on_scroll(move |e: &ScrollEvent| offset.set(e.offset.x.0))
                    .child(strip())
                    .into_element()
            } else {
                strip().into_element()
            }
        }))
        .child(arrow(false))
        .child(arrow(true))
        .child(when(
            move || in_toolbar && hint_visible.get(),
            move || {
                nsh_core::element::overlay()
                    .anchor(&root_ref)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(px(4.))
                    .margin(px(8.))
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .role(AccessibilityRole::None)
                    .child(super::table::layer_content(|| {
                        view()
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(theme::radius_inner)
                            .border(px(1.))
                            .border_color(theme::portal_border)
                            .bg(theme::surface)
                            .text_color(theme::portal_foreground)
                            .shadow_sm()
                            .child(
                                text(local(
                                    "Use Left and Right arrow keys to navigate",
                                    "使用左右方向键导航",
                                ))
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(16.))),
                            )
                    }))
            },
        ))
}
impl TabListElement {
    pub fn on_change(self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.change_handler(TabChangeHandler(SyncCallbackProp::new(move |value| {
            handler(&value)
        })))
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Value requested from the owning strip on activation.
    pub value: Prop<SharedString>,
    /// Visible and accessible label.
    pub label: Prop<SharedString>,
    /// Only draw the icon and trailing content while retaining the accessible name.
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    /// External destination in the navigation pattern.
    pub href: Prop<Option<SharedString>>,
    /// Custom link component override for router integration.
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    /// The id on the native TabPanel controlled by this tab.
    pub panel_id: Prop<Option<SharedString>>,
    /// Leading content.
    pub icon: Prop<Option<NodeContent>>,
    /// Leading content when selected, falling back to icon.
    pub selected_icon: Prop<Option<NodeContent>>,
    /// Content following the tab label.
    pub end_content: Prop<Option<NodeContent>>,
    /// Skip this tab during keyboard navigation and suppress activation.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// A synchronous preventDefault cancels selection and navigation.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
}

/// An individual destination or panel selector inside a TabList.
#[component]
pub fn Tab(props: TabProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::link::provide_link_render_host(cx.__host());
    let ctx = use_tab_list_context();
    let selected = computed(move || ctx.value.get() == props.value.get());
    let node = ctx.stop(selected, computed(move || props.is_disabled.get()));
    let href = computed(move || {
        props
            .href
            .get()
            .filter(|url| ctx.pattern.get() == TabListPattern::Nav && super::valid_destination(url))
    });
    let nav = move || ctx.pattern.get() == TabListPattern::Nav;
    let panel =
        super::tab_panel::panel_target(cx.__host(), props.panel_id, computed(move || !nav()));
    let current_memo = computed(move || {
        (nav() && selected.get()).then_some(AccessibilityCurrent::True)
    });
    provide_context(super::breadcrumbs::BreadcrumbCurrent(current_memo));
    let custom_renderer = computed(move || {
        if props.is_disabled.get() || href.get().is_none() {
            return None;
        }
        super::nav_menu::custom_link_renderer(props.link_as.get())
    });
    let make_inner = move |base: View| {
        base.child(dynamic(move || {
            selected
                .get()
                .then(|| props.selected_icon.get())
                .flatten()
                .or_else(|| props.icon.get())
                .map(|icon| icon.render(cx.__host(), "tab-icon"))
        }))
        .child(when(
            move || !props.is_label_hidden.get(),
            move || text(props.label),
        ))
        .child(NodeContent::place(
            props.end_content,
            cx.__host(),
            "tab-end",
            |v| v,
        ))
    };
    dynamic(move || {
        if let Some(renderer) = custom_renderer.get() {
            let select = ctx.change;
            let focus_in_ctx = ctx.clone();
            let focus_out_ctx = ctx.clone();
            let focus_stop_ctx = ctx.clone();
            let focus_self_ctx = ctx.clone();
            let focus_click_ctx = ctx.clone();
            let delegating = signal(false);
            let no_inner_focus = signal(false);
            node.on_focus_in(move || {
                focus_in_ctx.focus.take(node);
                focus_in_ctx.focus.focused.set(Some(node));
            });
            node.on_focus_out(move || {
                if delegating.get_untracked() {
                    delegating.set(false);
                    no_inner_focus.set(true);
                    node.focus();
                    return;
                }
                if focus_out_ctx.focus.focused.try_get() == Some(Some(node)) {
                    focus_out_ctx.focus.focused.try_set(None);
                }
            });
            let min_h = match ctx.size.get() {
                TabListSize::Sm => 32.,
                TabListSize::Md => 36.,
                TabListSize::Lg => 40.,
            };
            let on_activate: Rc<dyn Fn()> = Rc::new(move || {
                focus_click_ctx.focus_clicked(node);
                let value = props.value.get_untracked();
                select.get_untracked().notify(value);
            });
            make_inner(
                ctx.surface_view(
                    view()
                        .element_ref(&node)
                        .relative()
                        .focusable(move || focus_stop_ctx.focus.tab_stop().get() == Some(node))
                        .on_focus(move || {
                            focus_self_ctx.focus.take(node);
                            focus_self_ctx.focus.focused.set(Some(node));
                            if !no_inner_focus.get_untracked() {
                                delegating.set(true);
                                node.focus_past(None, true);
                            }
                        })
                        .on_blur(move || {
                            if delegating.get_untracked() {
                                after_answer(move || {
                                    delegating.try_set(false);
                                });
                            }
                        }),
                    selected,
                    move || props.is_disabled.get(),
                ),
            )
            .child(dynamic(move || {
                let Some(url) = href.get() else {
                    return view().into_element();
                };
                super::nav_menu::render_custom_link_overlay(super::nav_menu::CustomLinkOverlay {
                    renderer: renderer.clone(),
                    host: cx.__host(),
                    key: format!("tab-link:{}", cx.__host()),
                    href: url,
                    label: Some(props.label.get()),
                    target: None,
                    rel: None,
                    is_external_link: false,
                    tooltip: None,
                    min_height: min_h,
                    click_handler: props.click_handler.get(),
                    on_activate: Some(on_activate.clone()),
                    current: Some(current_memo),
                })
                .into_element()
            }))
            .into_element()
        } else {
            let tab_focus_ctx = ctx.clone();
            make_inner(
                ctx.surface(node, selected, move || props.is_disabled.get())
                    .accessibility_controls(move || panel.get())
                    .role(move || {
                        if !nav() {
                            AccessibilityRole::Tab
                        } else if href.get().is_some() {
                            AccessibilityRole::Link
                        } else {
                            AccessibilityRole::Button
                        }
                    })
                    .label(props.label)
                    .disabled(props.is_disabled)
                    .__link_href(move || href.get().filter(|_| !props.is_disabled.get()))
                    .accessibility_state(move || AccessibilityState {
                        disabled: props.is_disabled.get(),
                        selected: !nav() && selected.get(),
                        current: (nav() && selected.get()).then_some(AccessibilityCurrent::True),
                        ..Default::default()
                    })
                    .on_press(move |press: &PressEvent| {
                        if props.is_disabled.get_untracked() {
                            return;
                        }
                        tab_focus_ctx.focus_clicked(node);
                        let select = ctx.change;
                        let value = props.value.get_untracked();
                        let href = href.get_untracked();
                        let activate = move || {
                            select.get_untracked().notify(value);
                            if let Some(url) = href
                                && nsh_core::open_url::check_url(&url).is_ok()
                            {
                                drop(open_url(url.to_string()));
                            }
                        };
                        if let Some(handler) = props.click_handler.get_untracked() {
                            let event = ButtonClickEvent::new(*press);
                            let handled = event.dispatch_to(&handler);
                            spawn(async move {
                                if handled.await.is_ok() && !event.action_prevented() {
                                    activate();
                                }
                            });
                        } else {
                            activate();
                        }
                    }),
            )
            .into_element()
        }
    })
}
impl TabElement {
    /// Observe activation before the strip changes its controlled value.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(move |_| handler()))
    }
    /// Cancel selection and navigation with the shared native click event.
    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}

#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TabMenuOption {
    pub value: SharedString,
    pub label: SharedString,
    pub icon: Option<NodeContent>,
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabMenuProps {
    /// Name of the menu and trigger before selection.
    pub label: Prop<SharedString>,
    /// Choices in display order.
    pub options: Prop<Vec<TabMenuOption>>,
}

#[derive(Clone, Debug, PartialEq, Props)]
struct TabMenuOptionRowProps {
    option: Prop<TabMenuOption>,
    selected_value: Prop<SharedString>,
    change: Prop<TabChangeHandler>,
    icon_host: Prop<Option<nsh_core::NodeId>>,
}

#[component]
fn TabMenuOptionRow(props: TabMenuOptionRowProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let is_selected = computed(move || props.selected_value.get() == props.option.get().value);
    let menu_ctx = use_context::<MenuSurfaceContext>();
    let close_ctx = menu_ctx.clone();
    let label_sig = signal(Some(props.option.get_untracked().label));
    effect(move || {
        label_sig.set(Some(props.option.get().label));
    });
    let host = props.icon_host.get_untracked().unwrap_or_else(|| cx.__host());
    MenuRow::selectable_view(
        menu_ctx,
        label_sig,
        || false,
        move |_| {
            let val = props.option.get_untracked().value;
            let handler = props.change.get_untracked();
            if let Some(ctx) = &close_ctx {
                ctx.with_root_owner(move || handler.notify(val));
                ctx.close(nsh_base::OpenChangeReason::Select);
            } else {
                handler.notify(val);
            }
        },
    )
    .role(AccessibilityRole::MenuItemRadio)
    .accessibility_state(move || AccessibilityState {
        checked: Some(if is_selected.get() {
            Checked::True
        } else {
            Checked::False
        }),
        ..Default::default()
    })
    .w_full()
    .min_h(px(32.))
    .px(px(8.))
    .py(px(6.))
    .gap(px(8.))
    .rounded(theme::radius_inner)
    .style_with(|s| inline_row(s, effective_rtl()))
    .items_center()
    .justify_between()
    .text_size(px(14.))
    .line_height(LineHeight::Points(px(20.)))
    .text_color(theme::ambient_foreground)
    .hover(|s| s.bg(|| theme::button_hover(interaction::transparent_fill())))
    .active(|s| s.bg(|| theme::button_pressed(interaction::transparent_fill())))
    .focus(|s| s.bg(theme::neutral))
    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
    .child(
        view()
            .flex_1()
            .min_w(px(0.))
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(8.))
            .child(dynamic(move || {
                let opt = props.option.get();
                opt.icon.map(|ic| {
                    theme::enable_icon_foreground_inheritance();
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(theme::secondary_foreground)
                        .child(super::icon::render_icon(
                            &ic.with_host_scope(host, format!("tab-menu:{}", opt.value)),
                            host,
                            "tab-menu-icon",
                            px(16.),
                        ))
                })
            }))
            .child(
                text(move || props.option.get().label)
                    .min_w(px(0.))
                    .truncate()
                    .style_with(move |s| {
                        if is_selected.get() {
                            s.font_weight(FontWeight::SEMIBOLD)
                        } else {
                            s.font_weight(FontWeight::NORMAL)
                        }
                    }),
            ),
    )
    .child(when(
        move || is_selected.get(),
        || {
            crate::icon("check")
                .size(IconSize::Sm)
                .color(IconColor::Accent)
        },
    ))
}

/// A tab-strip trigger for a popup of mutually exclusive choices.
#[component]
pub fn TabMenu(props: TabMenuProps, cx: Scope<NoEvent>) -> impl IntoElement {
    use super::dropdown_menu::*;
    let host = cx.__host();
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    theme::enable_icon_foreground_inheritance();
    provide_context(NotifyOnReselect);
    let ctx = use_tab_list_context();
    provide_context(TabMenuFocusGuard(ctx.suppress_menu_restore));
    let choice = computed(move || {
        props
            .options
            .with(|options| options.iter().find(|o| o.value == ctx.value.get()).cloned())
    });
    let selected = computed(move || choice.get().is_some());
    let node = ctx.stop(selected, computed(|| false));
    let value = ctx.value;
    let change = ctx.change;
    let open_trigger_sig = ctx.open_tab_menu_trigger;
    let render = move |trigger: &DropdownMenuTriggerProps| {
        trigger.trigger_ref.attach(node);
        let toggle = trigger.on_click.clone();
        let focus_ctx = ctx.clone();
        let is_open = trigger.is_menu_open;
        let pattern = ctx.pattern;
        let nav = move || pattern.get() == TabListPattern::Nav;
        let surface_ctx = ctx.clone();
        let outer_media = outer_media.clone();
        super::media_theme::restore_media_theme_scope(outer_media, move || {
            surface_ctx
                .surface(node, selected, || false)
                .role(move || {
                    if nav() {
                        AccessibilityRole::Button
                    } else {
                        AccessibilityRole::Tab
                    }
                })
                .label(move || choice.get().map_or_else(|| props.label.get(), |o| o.label))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(is_open),
                    has_popup: true,
                    selected: !nav() && selected.get(),
                    current: (nav() && selected.get()).then_some(AccessibilityCurrent::True),
                    ..Default::default()
                })
                .on_press(move |event: &PressEvent| {
                    focus_ctx.focus_clicked(node);
                    toggle.call_event(Some(DropdownMenuTriggerEvent {
                        default_prevented: false,
                        detail: Some(event.clicks as f64),
                    }))
                })
                .child(text(move || {
                    choice.get().map_or_else(|| props.label.get(), |o| o.label)
                }))
                .child(
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| theme::chevron_rotation(s, is_open))
                        .child(
                            crate::icon("chevronDown")
                                .size(IconSize::Sm)
                                .color(IconColor::Inherit),
                        ),
                )
        })
    };
    dropdown_menu()
        .on_open_change(move |is_open: &bool| {
            if *is_open {
                open_trigger_sig.set(Some(node));
            } else if open_trigger_sig.get_untracked() == Some(node) {
                open_trigger_sig.set(None);
            }
        })
        .render_trigger(render)
        .child(
        view()
            .role(AccessibilityRole::Group)
            .label(props.label)
            .child(
                text(props.label)
                    .role(AccessibilityRole::Header)
                    .text_size(px(12.))
                    .line_height(LineHeight::Points(px(16.)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::secondary_foreground)
                    .px(px(8.))
                    .py(px(4.)),
            )
            .child(each(
                move || props.options.get(),
                |o| o.value.clone(),
                move |option, _| {
                    tab_menu_option_row()
                        .option(option)
                        .selected_value(value)
                        .change(change)
                        .icon_host(Some(host))
                },
            )),
    )
}
