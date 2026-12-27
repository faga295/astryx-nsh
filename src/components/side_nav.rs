use super::{
    chat::slot,
    field::{effective_rtl, inline_row, local, tip},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
    interactive_card::activate,
    nav_menu::NavHoverController,
};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ButtonSize, CallbackProp, IconColor, IconSize,
    LinkComponentType, LinkDestination, LinkTextType, NodeContent, ResizableRegion,
    ResizeController, TextColor, TextType, ThemedTextColor, theme,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes, after_render, open_url},
    prelude::*,
};
use std::rc::Rc;

#[derive(Clone)]
struct SideNavSubtreeScope {
    in_flyout: Memo<bool>,
    depth: Memo<u32>,
    close_flyout: Option<Rc<dyn Fn()>>,
}

#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct SideNavCollapsibleConfig {
    pub default_is_collapsed: Option<bool>,
    pub is_collapsed: Option<bool>,
    pub on_collapsed_change: Option<CallbackProp<bool>>,
    pub has_button: Option<bool>,
    pub button_label: Option<SharedString>,
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct SideNavResizeConfig {
    pub default_width: Option<f32>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum SideNavResize {
    Enabled(bool),
    Config(SideNavResizeConfig),
    Region(ResizableRegion),
}
impl JsValue for SideNavResize {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "boolean | {} | {}",
            SideNavResizeConfig::ts_type(t),
            ResizableRegion::ts_type(t)
        )
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(b) = v.as_bool() {
            Ok(Self::Enabled(b))
        } else if !v.field("props")?.get().is_nullish() {
            ResizableRegion::from_js(v).map(Self::Region)
        } else {
            SideNavResizeConfig::from_js(v).map(Self::Config)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(b) => b.to_js(h),
            Self::Region(c) => c.to_js(h),
            Self::Config(c) => c.to_js(h),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum SideNavCollapsible {
    Enabled(bool),
    Config(SideNavCollapsibleConfig),
}
impl JsValue for SideNavCollapsible {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("boolean | {}", SideNavCollapsibleConfig::ts_type(t))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(b) = v.as_bool() {
            Ok(Self::Enabled(b))
        } else {
            SideNavCollapsibleConfig::from_js(v).map(Self::Config)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(b) => b.to_js(h),
            Self::Config(c) => c.to_js(h),
        }
    }
}
#[derive(Clone, Copy)]
struct Collapse {
    config: Memo<SideNavCollapsibleConfig>,
    enabled: Memo<bool>,
    collapsed: Memo<bool>,
    own: Signal<bool>,
    region: Memo<Option<ResizableRegion>>,
}

impl Collapse {
    fn new(
        option: Prop<Option<SideNavCollapsible>>,
        region: Memo<Option<ResizableRegion>>,
    ) -> Self {
        Self::new_with_default(option, region, false)
    }

    fn new_with_default(
        option: Prop<Option<SideNavCollapsible>>,
        region: Memo<Option<ResizableRegion>>,
        default_enabled: bool,
    ) -> Self {
        let config = computed(move || match option.get() {
            Some(SideNavCollapsible::Config(c)) => c,
            _ => Default::default(),
        });
        let enabled = computed(move || match option.get() {
            Some(SideNavCollapsible::Enabled(flag)) => flag,
            Some(SideNavCollapsible::Config(_)) => true,
            None => default_enabled,
        });
        let own = signal(config.get_untracked().default_is_collapsed.unwrap_or(false));
        let collapsed = computed(move || {
            enabled.get()
                && config
                    .get()
                    .is_collapsed
                    .or_else(|| region.get().map(|r| r.is_collapsed))
                    .unwrap_or_else(|| own.get())
        });
        Self {
            config,
            enabled,
            collapsed,
            own,
            region,
        }
    }
    fn toggle(self) {
        if !self.enabled.get_untracked() {
            return;
        }
        let next = !self.collapsed.get_untracked();
        let config = self.config.get_untracked();
        if let Some(region) = self.region.get_untracked() {
            let job = if next { region.collapse } else { region.expand }.call(());
            spawn(async move {
                let _ = job.await;
            });
        } else if config.is_collapsed.is_none() {
            self.own.set(next);
        }
        if let Some(cb) = config.on_collapsed_change {
            let job = cb.call(next);
            spawn(async move {
                let _ = job.await;
            });
        }
    }
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct SideNavCollapseState {
    pub is_collapsed: bool,
    pub is_collapsible: bool,
    pub toggle: crate::UiAction,
}

#[class(interface)]
pub struct SideNavImperativeCollapseHandle {
    state: std::rc::Rc<std::cell::Cell<Option<(bool, bool)>>>,
    toggle: crate::UiAction,
}
#[class]
impl SideNavImperativeCollapseHandle {
    /// Read the current collapse state from outside the navigation tree.
    pub fn get_collapse_state(&self) -> Option<SideNavCollapseState> {
        let (is_collapsed, is_collapsible) = self.state.get()?;
        Some(SideNavCollapseState {
            is_collapsed,
            is_collapsible,
            toggle: self.toggle.clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct SideNavProps {
    pub handle_ref: Prop<Option<super::control_ref::ControlRef<SideNavImperativeCollapseHandle>>>,
    pub header: Prop<Option<NodeContent>>,
    pub top_content: Prop<Option<NodeContent>>,
    pub children: Prop<NodeContent>,
    pub footer: Prop<Option<NodeContent>>,
    pub footer_icons: Prop<Option<NodeContent>>,
    pub collapsible: Prop<Option<SideNavCollapsible>>,
    pub resizable: Prop<Option<SideNavResize>>,
}
/// A navigation landmark with a scrollable body and an optional collapsible icon rail.
#[component]
pub fn SideNav(props: SideNavProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::app_shell::reset_app_shell_top_nav_slot();
    let region = computed(move || match props.resizable.get() {
        Some(SideNavResize::Region(r)) => Some(r),
        _ => None,
    });
    let config = computed(move || match props.resizable.get() {
        Some(SideNavResize::Config(c)) => c,
        _ => Default::default(),
    });
    let width = signal(config.get_untracked().default_width.unwrap_or(260.));
    let collapse = Collapse::new(props.collapsible, region);
    super::control_ref::ControlRef::install(props.handle_ref, move || {
        let state = std::rc::Rc::new(std::cell::Cell::new(None));
        let snapshot = state.clone();
        effect(move || snapshot.set(Some((collapse.collapsed.get(), collapse.enabled.get()))));
        let closed = state.clone();
        cleanup(move || closed.set(None));
        SideNavImperativeCollapseHandle {
            state,
            toggle: crate::UiAction::new(move || collapse.toggle()),
        }
    });
    provide_context(collapse);
    let shell_mobile = use_context::<super::app_shell::MobileShellScope>();
    if let Some(scope) = shell_mobile {
        super::top_nav::register_shell_side_nav(scope.mobile_nav_id.get());
    }
    let in_app_shell = shell_mobile.is_some();
    let expanded = move || !collapse.collapsed.get();
    view()
        .style_with(|s| inline_row(s, effective_rtl()))
        .style_when(move || in_app_shell, |s| s.h(relative(1.)))
        .min_h(px(0.))
        .flex_shrink(1.0_f32)
        .text_color(theme::foreground)
        .child(
            view()
                .style_when(move || in_app_shell, |s| s.h(relative(1.)))
                .role(AccessibilityRole::Navigation)
                .label(move || local("Side navigation", "侧边导航"))
                .style_with(move |s| {
                    let s = if reduce_motion() {
                        s.transition_none()
                    } else {
                        let [x1, y1, x2, y2] = theme::EASE_STANDARD;
                        s.transition_all()
                            .duration(theme::DURATION_MEDIUM)
                            .ease_bezier(x1, y1, x2, y2)
                    };
                    s.w(px(if expanded() {
                        region.get().map_or_else(|| width.get(), |r| r.size)
                    } else {
                        48.
                    }))
                })
                .px(move || px(if expanded() { 8. } else { 6. }))
                .py(px(8.))
                .min_h(px(0.))
                .gap(px(4.))
                .child(when(
                    move || props.header.get().as_ref().is_some_and(super::chat::visible),
                    move || {
                        view()
                            .pb(px(8.))
                            .child(slot(props.header, cx.__host(), "header"))
                    },
                ))
                .child(when(
                    move || {
                        props
                            .top_content
                            .get()
                            .as_ref()
                            .is_some_and(super::chat::visible)
                    },
                    move || {
                        view()
                            .w_full()
                            .style_when(move || !expanded(), |s| s.items_center())
                            .child(slot(props.top_content, cx.__host(), "topContent"))
                    },
                ))
                .child(scroll().flex_auto().min_h(px(0.)).child(
                    view().gap(px(2.)).child(dynamic(move || {
                        props.children.get().render(cx.__host(), "children")
                    })),
                ))
                .child(when(
                    move || {
                        props
                            .footer
                            .get()
                            .as_ref()
                            .is_some_and(super::chat::visible)
                    },
                    move || {
                        view()
                            .w_full()
                            .style_when(move || !expanded(), |s| s.items_center())
                            .child(slot(props.footer, cx.__host(), "footer"))
                    },
                ))
                .child(slot(props.footer_icons, cx.__host(), "footerIcons"))
                .child(when(
                    move || {
                        collapse.enabled.get() && collapse.config.get().has_button.unwrap_or(true)
                    },
                    side_nav_collapse_button,
                )),
        )
        .child(when(
            move || {
                expanded()
                    && !matches!(
                        props.resizable.get(),
                        None | Some(SideNavResize::Enabled(false))
                    )
            },
            move || {
                crate::resize_handle(move || local("Resize navigation", "调整导航宽度"))
                    .size(width)
                    .min_size(move || config.get().min_width.unwrap_or(180.))
                    .max_size(move || config.get().max_width.unwrap_or(480.))
                    .resizable(move || region.get().map(ResizeController::Region))
                    .on_resize(move |v: &f32| width.set(*v))
            },
        ))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct SideNavCollapseButtonProps {
    pub label: Prop<Option<SharedString>>,
    pub size: Prop<Option<ButtonSize>>,
    pub children: Prop<Option<NodeContent>>,
    pub collapsible: Prop<Option<SideNavCollapsible>>,
}
#[component]
pub fn SideNavCollapseButton(
    props: SideNavCollapseButtonProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let parent = use_context::<Collapse>();
    let external = Collapse::new(props.collapsible, computed(|| None));
    let state = move || {
        if props.collapsible.get().is_some() {
            Some(external)
        } else {
            parent
        }
    };
    let label = move || {
        props
            .label
            .get()
            .or_else(|| state().and_then(|s| s.config.get().button_label))
            .unwrap_or_else(|| {
                if state().is_some_and(|s| s.collapsed.get()) {
                    local("Expand navigation", "展开导航")
                } else {
                    local("Collapse navigation", "收起导航")
                }
                .into()
            })
    };
    when(
        move || state().is_some_and(|s| s.enabled.get()),
        move || {
            theme::enable_icon_foreground_inheritance();
            let side_dim = move || {
                px(match props.size.get().unwrap_or_default() {
                    ButtonSize::Sm => 28.,
                    ButtonSize::Md => 32.,
                    ButtonSize::Lg => 36.,
                })
            };
            let btn = interaction::interactive_chrome(
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(label)
                    .text_color(theme::secondary_foreground)
                    .size(side_dim)
                    .min_w(side_dim)
                    .min_h(side_dim)
                    .rounded(theme::radius_element)
                    .items_center()
                    .justify_center()
                    .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
                    .accessibility_state(move || AccessibilityState {
                        expanded: state().map(|s| !s.collapsed.get()),
                        ..Default::default()
                    })
                    .on_press(move || {
                        if let Some(s) = state() {
                            s.toggle()
                        }
                    })
                    .child(dynamic(move || {
                        props.children.get().map_or_else(
                            || {
                                view()
                                    .items_center()
                                    .justify_center()
                                    .style_with(move |s| {
                                        let collapsed =
                                            state().is_some_and(|st| st.collapsed.get());
                                        let rtl = effective_rtl();
                                        let base = theme::transition_transform(
                                            s,
                                            theme::MotionSpec::FAST,
                                        );
                                        let mirrored = if rtl { base.scale_x(-1.0) } else { base };
                                        mirrored.rotate(deg(if collapsed { 180.0 } else { 0.0 }))
                                    })
                                    .child(
                                        crate::icon("chevronLeft")
                                            .size(IconSize::Sm)
                                            .color(IconColor::Inherit),
                                    )
                                    .into_element()
                            },
                            |v| v.render(cx.__host(), "children"),
                        )
                    })),
                || true,
                interaction::transparent_fill,
                InteractiveChromeOptions {
                    overlay: true,
                    press_scale: true,
                    focus_ring: FocusRingTone::Accent,
                },
            );
            btn
        },
    )
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct SideNavItemProps {
    pub label: Prop<SharedString>,
    pub icon: Prop<Option<NodeContent>>,
    pub selected_icon: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_selected: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub href: Prop<Option<SharedString>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub actions: Prop<Option<NodeContent>>,
    pub children: Prop<Option<NodeContent>>,
    pub collapsible: Prop<Option<SideNavCollapsible>>,
    #[prop(default)]
    pub size: Prop<ButtonSize>,
}
#[component]
pub fn SideNavItem(props: SideNavItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::link::provide_link_render_host(cx.__host());
    let parent = use_context::<Collapse>();
    let parent_subtree = use_context::<SideNavSubtreeScope>();
    let mobile_shell = use_context::<super::app_shell::MobileShellScope>();
    let close_mobile = move || {
        if let Some(shell) = mobile_shell
            && shell.is_mobile.get_untracked()
            && shell.is_mobile_nav_open.get_untracked()
        {
            shell.close_mobile_nav();
        }
    };
    let parent_in_flyout = parent_subtree.as_ref().map(|scope| scope.in_flyout);
    let parent_depth = parent_subtree.as_ref().map(|scope| scope.depth);
    let in_flyout = computed(move || parent_in_flyout.is_some_and(|flag| flag.get()));
    let depth_memo = computed(move || parent_depth.map_or(0, |d| d.get()));
    let depth = move || depth_memo.get();
    let flyout_parent_close = parent_subtree
        .as_ref()
        .and_then(|scope| scope.close_flyout.clone());
    let rail = move || !in_flyout.get() && parent.is_some_and(|s| s.collapsed.get());
    let has_children = move || props.children.get().is_some();
    let group = Collapse::new_with_default(props.collapsible, computed(|| None), true);
    let flyout = NavHoverController::new(false);
    // Provide reactive subtree scope on SideNavItem's root Owner so JS-projected
    // `NodeContent::Script` children inside the collapsed flyout portal observe
    // `in_flyout == true` (expanded rows, depth 0, and flyout close callback).
    let child_in_flyout = computed(move || in_flyout.get() || (rail() && flyout.open.get()));
    let child_depth = computed(move || {
        if in_flyout.get() {
            depth() + 1
        } else if rail() && flyout.open.get() {
            0
        } else {
            depth() + 1
        }
    });
    let child_close: Rc<dyn Fn()> = if let Some(parent_close) = flyout_parent_close.clone() {
        parent_close
    } else {
        Rc::new(move || flyout.dismiss())
    };
    provide_context(SideNavSubtreeScope {
        in_flyout: child_in_flyout,
        depth: child_depth,
        close_flyout: Some(child_close),
    });
    let anchor = element_ref();
    let focus_ref = element_ref();
    flyout.track_trigger(focus_ref);
    let flyout_presence = theme::LayerPresence::new(
        move || rail() && flyout.open.get() && has_children(),
        theme::DURATION_EXIT,
        false,
    );
    flyout.bind_escape(focus_ref, move || rail() && has_children(), None);
    let primary = move || props.href.get().is_some() || props.click_handler.get().is_some();
    let is_collapsible_parent = move || has_children() && group.enabled.get();
    let is_expanded_group = move || !group.collapsed.get();
    let toggle = move || {
        if rail() {
            flyout.toggle_from_click();
        } else {
            group.toggle()
        }
    };
    let name = move || props.label.get();
    let outer_media = super::media_theme::current_media_scope();
    theme::enable_icon_foreground_inheritance();

    // Smooth expand/collapse animation state for nested children. The group
    // always stays mounted (state/focus survive) and is hidden by collapsed
    // height rather than removed after a timer.
    let children_open_visual = signal(is_expanded_group());
    let children_measured_h = signal(None::<f32>);
    let anim_gen = stored(0u64);
    let children_enter_task = stored(None::<nsh_core::element::Spawned<()>>);
    effect(move || {
        let want_open = !rail() && has_children() && is_expanded_group();
        let ticket = anim_gen.get().wrapping_add(1);
        anim_gen.replace(ticket);
        if let Some(task) = children_enter_task.replace(None) {
            task.cancel();
        }
        if want_open {
            if reduce_motion() {
                children_open_visual.set(true);
            } else {
                children_enter_task.replace(theme::schedule_enter_frame(move || {
                    if anim_gen.get() == ticket {
                        children_open_visual.set(true);
                    }
                }));
            }
        } else {
            children_open_visual.set(false);
        }
    });

    let body = move || {
        view()
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .min_w(px(0.))
            .w_full()
            .style_when(rail, |s| s.justify_center())
            .gap(px(10.))
            .child(dynamic(move || {
                (if props.is_selected.get() {
                    props.selected_icon.get()
                } else {
                    None
                })
                .or_else(|| props.icon.get())
                .map(|i| {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(move || {
                            if props.is_selected.get() {
                                theme::foreground()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .child(super::icon::render_icon(&i, cx.__host(), "icon", px(16.)))
                })
            }))
            .child(when(
                move || !rail(),
                move || {
                    text(name)
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(14.))
                        .line_height(LineHeight::Multiple(20. / 14.))
                        .text_color(theme::foreground)
                        .style_with(move |s| {
                            if props.is_selected.get() {
                                s.font_weight(FontWeight::SEMIBOLD)
                            } else {
                                s.font_weight(FontWeight::NORMAL)
                            }
                        })
                },
            ))
            .child(when(
                move || !rail() && !primary() && is_collapsible_parent(),
                move || {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(theme::secondary_foreground)
                        .style_with(move |s| theme::chevron_rotation(s, is_expanded_group()))
                        .child(
                            crate::icon("chevronDown")
                                .size(IconSize::Sm)
                                .color(IconColor::Inherit),
                        )
                },
            ))
    };

    let host = cx.__host();
    let current_memo = computed(move || {
        props
            .is_selected
            .get()
            .then_some(AccessibilityCurrent::Page)
    });
    provide_context(super::breadcrumbs::BreadcrumbCurrent(current_memo));
    let valid_href = computed(move || {
        props
            .href
            .get()
            .filter(|v| !props.is_disabled.get() && super::valid_destination(v))
    });
    let custom_renderer = computed(move || {
        if valid_href.get().is_none() {
            return None;
        }
        super::nav_menu::custom_link_renderer(props.link_as.get())
    });
    let style_item_visual = move |base: View| {
        let enabled = move || !props.is_disabled.get();
        interaction::interactive_cursor(
            base.w_full()
                .min_w(px(0.))
                .rounded(theme::radius_element)
                .style_with(move |s| {
                    let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                    let s = if props.is_selected.get() {
                        s.bg(theme::neutral())
                    } else {
                        s
                    };
                    if props.is_disabled.get() {
                        s.opacity(0.5)
                    } else {
                        s
                    }
                })
                .hover(move |s| {
                    s.bg(move || {
                        if props.is_selected.get() {
                            theme::neutral()
                        } else if props.is_disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            theme::button_hover(AdaptiveColor::TRANSPARENT)
                        }
                    })
                })
                .active(move |s| {
                    s.bg(move || {
                        if props.is_selected.get() {
                            theme::neutral()
                        } else if props.is_disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            theme::button_pressed(AdaptiveColor::TRANSPARENT)
                        }
                    })
                })
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .min_h(move || {
                    px(match props.size.get() {
                        ButtonSize::Sm => 28.,
                        ButtonSize::Md => 32.,
                        ButtonSize::Lg => 36.,
                    })
                })
                .ps(move || {
                    if rail() {
                        px(0.)
                    } else {
                        px(8. + 24. * (depth() as f32))
                    }
                })
                .pe(move || px(if rail() { 0. } else { 8. }))
                .py(px(4.))
                .justify_center()
                .tooltip(tip(move || {
                    if rail() && !flyout.open.get() {
                        name()
                    } else {
                        SharedString::default()
                    }
                }))
                .on_mouse_enter(move |_: &MouseEvent| {
                    if rail() && has_children() && !props.is_disabled.get() {
                        flyout.on_trigger_enter(150, None);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    if rail() && has_children() {
                        flyout.on_trigger_leave(200);
                    }
                })
                .child(body()),
            enabled,
        )
    };
    let item_surface = move || {
        let close_flyout = flyout_parent_close.clone();
        if let Some(renderer) = custom_renderer.get() {
            let min_h = match props.size.get() {
                ButtonSize::Sm => 28.,
                ButtonSize::Md => 32.,
                ButtonSize::Lg => 36.,
            };
            style_item_visual(view().element_ref(&focus_ref).relative().flex_1())
                .child(dynamic(move || {
                    let Some(url) = valid_href.get() else {
                        return view().into_element();
                    };
                    super::nav_menu::render_custom_link_overlay(
                        super::nav_menu::CustomLinkOverlay {
                            renderer: renderer.clone(),
                            host,
                            key: format!("side-nav-link:{host}"),
                            href: url,
                            label: Some(name()),
                            target: None,
                            rel: None,
                            is_external_link: false,
                            tooltip: None,
                            min_height: min_h,
                            click_handler: props.click_handler.get(),
                            on_activate: Some({
                                let close_flyout = close_flyout.clone();
                                Rc::new(move || {
                                    if let Some(close) = close_flyout.clone() {
                                        close();
                                    }
                                    close_mobile();
                                })
                            }),
                            current: Some(current_memo),
                        },
                    )
                    .into_element()
                }))
                .into_element()
        } else {
            style_item_visual(
                view()
                    .element_ref(&focus_ref)
                    .flex_1()
                    .focusable(true)
                    .disabled(props.is_disabled)
                    .label(name)
                    .role(move || {
                        if props.href.get().is_some() {
                            AccessibilityRole::Link
                        } else {
                            AccessibilityRole::Button
                        }
                    })
                    .__link_href(move || valid_href.get())
                    .accessibility_state(move || AccessibilityState {
                        current: props
                            .is_selected
                            .get()
                            .then_some(AccessibilityCurrent::Page),
                        expanded: (has_children() && !primary()).then(|| {
                            if rail() {
                                flyout.open.get()
                            } else {
                                is_expanded_group()
                            }
                        }),
                        ..Default::default()
                    })
                    .on_press(move |p: &PressEvent| {
                        if !props.is_disabled.get() {
                            if has_children() && !primary() {
                                toggle()
                            } else if let Some(close) = close_flyout.clone() {
                                let event = ButtonClickEvent::new(*p);
                                let handler = props.click_handler.get_untracked();
                                let href = valid_href.get_untracked();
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
                                    if let Some(url) = href
                                        && nsh_core::open_url::check_url(&url).is_ok()
                                    {
                                        drop(open_url(url.to_string()));
                                    }
                                    close();
                                    close_mobile();
                                });
                            } else {
                                activate(
                                    *p,
                                    props.click_handler.get(),
                                    valid_href.get_untracked(),
                                );
                                close_mobile();
                            }
                        }
                    }),
            )
            .into_element()
        }
    };

    when(
        move || !rail() || props.icon.get().is_some(),
        move || {
            let item_surface = item_surface.clone();
            view()
                .w_full()
                .text_color(theme::foreground)
                .child(
                    view()
                        .w_full()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .gap(px(4.))
                        .child(
                            view()
                                .element_ref(&anchor)
                                .flex_1()
                                .min_w(px(0.))
                                .flex_row()
                                .items_center()
                                .child(dynamic(item_surface)),
                        )
                        .child(when(
                            move || !rail(),
                            move || slot(props.end_content, host, "endContent"),
                        ))
                        .child(when(
                            move || !rail() && has_children() && primary() && group.enabled.get(),
                            move || {
                                crate::icon_button(
                                    move || {
                                        format!("{} {}", local("Toggle", "展开或收起"), name())
                                    },
                                    NodeContent::new(move || {
                                        view()
                                            .items_center()
                                            .justify_center()
                                            .style_with(move |s| {
                                                theme::chevron_rotation(s, is_expanded_group())
                                            })
                                            .child(
                                                crate::icon("chevronDown")
                                                    .size(IconSize::Sm)
                                                    .color(IconColor::Inherit),
                                            )
                                    }),
                                )
                                .is_disabled(props.is_disabled)
                                .on_click(toggle)
                            },
                        ))
                        .child(when(
                            move || !rail(),
                            move || slot(props.actions, host, "actions"),
                        )),
                )
                .child(when(
                    move || !rail() && has_children(),
                    move || {
                        view()
                            .w_full()
                            .style_when(move || !children_open_visual.get(), |s| {
                                s.overflow_hidden()
                            })
                            .accessibility_elements_hidden(move || !children_open_visual.get())
                            .pointer_events(move || {
                                if children_open_visual.get() {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                }
                            })
                            .style_with(move |s| {
                                let open_vis = children_open_visual.get();
                                let s = if reduce_motion() {
                                    s.transition_none()
                                } else {
                                    let [x1, y1, x2, y2] = theme::EASE_STANDARD;
                                    s.transition_all()
                                        .duration(theme::DURATION_MEDIUM)
                                        .ease_bezier(x1, y1, x2, y2)
                                };
                                if open_vis {
                                    let s = s.opacity(1.0);
                                    if let Some(h) = children_measured_h.get() {
                                        s.max_h(px(h + 2.0))
                                    } else {
                                        s
                                    }
                                } else {
                                    s.opacity(0.0).max_h(px(0.))
                                }
                            })
                            .child(
                                view()
                                    .w_full()
                                    .gap(px(2.))
                                    .on_layout(move |bounds: &Bounds<Points>| {
                                        if bounds.size.height.0 > 0.0 {
                                            children_measured_h.set(Some(bounds.size.height.0));
                                        }
                                    })
                                    .child(slot(props.children, host, "children")),
                            )
                    },
                ))
                .child(when(
                    move || flyout_presence.rendered.get(),
                    move || {
                        let _ = outer_media;
                        let closing = move || {
                            flyout_presence.rendered.get()
                                && !(rail() && flyout.open.get() && has_children())
                        };
                        super::anchored_overlay::AnchoredOverlay::new(
                            super::anchored_overlay::AnchorSource::Node(anchor),
                            closing,
                        )
                            .placement(move || {
                                if effective_rtl() {
                                    Placement::Left
                                } else {
                                    Placement::Right
                                }
                            })
                            .align(Align::Start)
                            .offset(px(6.))
                            .build()
                            .on_cancel(move || flyout.dismiss())
                            .on_press_outside(move |_: &nsh_core::geometry::Point<Points>| {
                                flyout.dismiss()
                            })
                            .child(super::table::layer_content(move || {
                                let panel_ref = element_ref();
                                flyout.track_panel(panel_ref);
                                view()
                                    .element_ref(&panel_ref)
                                    .min_w(px(180.))
                                    .p(px(4.))
                                    .gap(px(2.))
                                    .rounded(theme::radius_container)
                                    .border(px(1.))
                                    .border_color(theme::portal_border)
                                    .bg(theme::surface)
                                    .text_color(theme::portal_foreground)
                                    .shadow_lg()
                                    .style_with(move |s| {
                                        theme::layer_enter_style(
                                            s,
                                            flyout_presence.entered.get(),
                                            theme::LayerMotionPlacement::End,
                                            effective_rtl(),
                                        )
                                    })
                                    .on_mouse_enter(move |_: &MouseEvent| flyout.on_panel_enter())
                                    .on_mouse_leave(move |_: &MouseEvent| {
                                        flyout.on_panel_leave(200)
                                    })
                                    .child(
                                        view()
                                            .px(px(8.))
                                            .py(px(4.))
                                            .child(
                                                text(name)
                                                    .text_size(px(12.))
                                                    .line_height(LineHeight::Points(px(16.)))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme::secondary_foreground),
                                            ),
                                    )
                                    .child(slot(props.children, host, "flyout"))
                            }))
                    },
                ))
        },
    )
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct SideNavSectionProps {
    pub title: Prop<SharedString>,
    pub subtitle: Prop<Option<SharedString>>,
    pub children: Prop<NodeContent>,
    pub end_content: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_header_hidden: Prop<bool>,
}
#[component]
pub fn SideNavSection(props: SideNavSectionProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let nav = use_context::<Collapse>();
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .gap(px(2.))
        .text_color(theme::foreground)
        .child(when(
            move || !nav.is_some_and(|n| n.collapsed.get()),
            move || {
                dynamic(move || {
                    if props.is_header_hidden.get() {
                        crate::visually_hidden(move || props.title.get())
                            .role(AccessibilityRole::Header)
                            .into_element()
                    } else {
                        view()
                            .style_with(|s| inline_row(s, effective_rtl()))
                            .items_center()
                            .px(px(8.))
                            .py(px(4.))
                            .child(
                                view()
                                    .flex_1()
                                    .child(
                                        text(props.title)
                                            .role(AccessibilityRole::Header)
                                            .text_size(px(12.))
                                            .line_height(LineHeight::Points(px(16.)))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::secondary_foreground),
                                    )
                                    .child(dynamic(move || {
                                        props.subtitle.get().map(|s| {
                                            text(s)
                                                .text_size(px(12.))
                                                .line_height(LineHeight::Points(px(16.)))
                                                .text_color(theme::secondary_foreground)
                                        })
                                    })),
                            )
                            .child(slot(props.end_content, cx.__host(), "endContent"))
                            .into_element()
                    }
                })
            },
        ))
        .child(dynamic(move || {
            props.children.get().render(cx.__host(), "children")
        }))
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct SideNavHeadingProps {
    pub heading: Prop<SharedString>,
    pub heading_href: Prop<Option<LinkDestination>>,
    pub superheading: Prop<Option<SharedString>>,
    pub superheading_href: Prop<Option<LinkDestination>>,
    pub subheading: Prop<Option<SharedString>>,
    pub subheading_href: Prop<Option<LinkDestination>>,
    pub icon: Prop<Option<NodeContent>>,
    pub header_end_content: Prop<Option<NodeContent>>,
    pub menu: Prop<Option<NodeContent>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
}
#[component]
pub fn SideNavHeading(props: SideNavHeadingProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let owner = Owner::current();
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    super::link::provide_link_render_host(host);
    let nav = use_context::<Collapse>();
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
    provide_context(super::nav_menu::NavHeadingCloseScope {
        owner,
        open: ctrl.open,
        close: close_and_restore.clone(),
        want_focus_first,
        menu_mounted,
        menu_generation,
        menu_freeze_depth,
    });
    let line = move |title: Prop<Option<SharedString>>,
                     href: Prop<Option<LinkDestination>>,
                     heading: bool,
                     interactive_links: bool| {
        dynamic(move || {
            title.get().map(|t| {
                if interactive_links && href.get().is_some() {
                    let (text_type, color) = if heading {
                        (
                            LinkTextType::Builtin(TextType::Large),
                            ThemedTextColor::Builtin(TextColor::Primary),
                        )
                    } else {
                        (
                            LinkTextType::Builtin(TextType::Supporting),
                            ThemedTextColor::Builtin(TextColor::Secondary),
                        )
                    };
                    crate::link(NodeContent::from(t))
                        .href(href)
                        .link_as(props.link_as)
                        .text_type(text_type)
                        .color(Some(color))
                        .has_underline(false)
                        .into_element()
                } else if heading {
                    text(t)
                        .role(AccessibilityRole::Header)
                        .text_size(px(17.))
                        .line_height(LineHeight::Multiple(24. / 17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground)
                        .into_element()
                } else {
                    text(t)
                        .text_size(px(12.))
                        .text_color(theme::secondary_foreground)
                        .into_element()
                }
            })
        })
    };
    let collapsed = move || nav.is_some_and(|n| n.collapsed.get());
    let anchor_size = signal((px(244.), px(36.)));

    let make_row = move |interactive_links: bool| {
        view()
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .style_when(collapsed, |s| s.w_full().justify_center())
            .gap(move || px(if collapsed() { 0. } else { 8. }))
            .child(slot(props.icon, host, "icon"))
            .child(when(
                move || !collapsed(),
                move || {
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .child(line(
                            props.superheading,
                            props.superheading_href,
                            false,
                            interactive_links,
                        ))
                        .child(line(
                            Prop::bind(move || Some(props.heading.get())),
                            props.heading_href,
                            true,
                            interactive_links,
                        ))
                        .child(line(
                            props.subheading,
                            props.subheading_href,
                            false,
                            interactive_links,
                        ))
                        .child(slot(
                            props.header_end_content,
                            host,
                            "headerEndContent",
                        ))
                },
            ))
    };
    ctrl.track_trigger(chevron_trigger_ref);
    ctrl.bind_escape_overlapping(
        chevron_trigger_ref,
        || true,
        Some(Rc::new(move || want_focus_first.set(false))),
    );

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
            let menu_btn_label = move || {
                format!(
                    "{}, {}",
                    props.heading.get(),
                    local("Open menu", "打开菜单")
                )
            };
            let close_btn_label = move || {
                format!(
                    "{}, {}",
                    props.heading.get(),
                    local("Close menu", "关闭菜单")
                )
            };
            let focus_open = focus_menu_or_replica.clone();
            let trigger_toggle: Rc<dyn Fn()> = Rc::new(move || {
                if ctrl.toggle_from_click() {
                    focus_open();
                }
            });
            let trigger_toggle_collapsed = trigger_toggle.clone();
            let trigger_toggle_expanded = trigger_toggle.clone();
            let trigger_inline = super::media_theme::restore_media_theme_scope(outer_media, move || {
                view()
                    .w_full()
                    .element_ref(&trigger_anchor)
                    .style_when(collapsed, |s| s.items_center())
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
                    .child(dynamic(move || {
                        if collapsed() {
                            interaction::interactive_chrome(
                                view()
                                    .element_ref(&chevron_trigger_ref)
                                    .role(AccessibilityRole::Button)
                                    .focusable(true)
                                    .label(move || props.heading.get())
                                    .accessibility_state(move || AccessibilityState {
                                        expanded: Some(ctrl.open.get()),
                                        has_popup: true,
                                        ..Default::default()
                                    })
                                    .size(px(32.))
                                    .rounded(theme::radius_element)
                                    .items_center()
                                    .justify_center()
                                    .on_mouse_enter(move |_: &MouseEvent| {
                                        ctrl.on_trigger_enter(150, None);
                                    })
                                    .on_mouse_leave(move |_: &MouseEvent| {
                                        ctrl.on_trigger_leave(200);
                                    })
                                    .on_press({
                                        let toggle = trigger_toggle_collapsed.clone();
                                        move || toggle()
                                    })
                                    .child(slot(props.icon, host, "icon")),
                                || true,
                                interaction::transparent_fill,
                                InteractiveChromeOptions::default(),
                            )
                            .into_element()
                        } else {
                            theme::enable_icon_foreground_inheritance();
                            let content_slot = dynamic(move || {
                                // Single-instance JS slot migration (Invariant #1): keep `make_row` mounted in
                                // only one place while the overlapping replica exists (including exit fade).
                                if menu_presence.rendered.get() {
                                    let (_, h) = anchor_size.get_untracked();
                                    view()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .h(h)
                                        .min_h(px(32.))
                                        .accessibility_elements_hidden(true)
                                        .into_element()
                                } else {
                                    view()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .child(make_row(true))
                                        .into_element()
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
                                        let toggle = trigger_toggle_expanded.clone();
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
                                .w_full()
                                .style_with(|s| inline_row(s, effective_rtl()))
                                .items_center()
                                .gap(px(4.))
                                .child(content_slot)
                                .child(chevron_btn)
                                .into_element()
                        }
                    }))
            });
            let close_for_overlay = close_and_restore.clone();
            let focus_for_replica = focus_menu_or_replica;
            view()
                .w_full()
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
                            .placement(move || {
                                if collapsed() {
                                    if effective_rtl() {
                                        Placement::Left
                                    } else {
                                        Placement::Right
                                    }
                                } else {
                                    Placement::Bottom
                                }
                            })
                            .align(Align::Start)
                            .offset(move || {
                                if collapsed() {
                                    px(6.)
                                } else {
                                    px(-(anchor_size.get().1.0 + 4.0))
                                }
                            })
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
                                let close_replica = close_layer.clone();
                                let focus_replica = focus_replica.clone();
                                let replica_header = when(
                                    move || !collapsed(),
                                    move || {
                                        let close_btn = close_replica.clone();
                                        let focus_btn = focus_replica.clone();
                                        interaction::transparent_interactive_chrome(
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
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .min_w(px(0.))
                                                        .child(make_row(false)),
                                                )
                                                .child(
                                                    view()
                                                        .size(px(28.))
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_color(theme::secondary_foreground)
                                                        .style_with(|s| {
                                                            theme::chevron_rotation(s, true)
                                                        })
                                                        .child(
                                                            crate::icon("chevronDown")
                                                                .size(IconSize::Sm)
                                                                .color(IconColor::Inherit),
                                                        ),
                                                ),
                                            || true,
                                        )
                                    },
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
                                            if collapsed() {
                                                theme::LayerMotionPlacement::End
                                            } else {
                                                theme::LayerMotionPlacement::Below
                                            },
                                            effective_rtl(),
                                        )
                                    })
                                    .on_mouse_enter(move |_: &MouseEvent| ctrl.on_panel_enter())
                                    .on_mouse_leave(move |_: &MouseEvent| ctrl.on_panel_leave(200))
                                    .child(replica_header)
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
