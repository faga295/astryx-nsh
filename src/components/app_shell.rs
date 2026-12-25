//! Page shell with responsive navigation and a named main scroll region.
use super::{
    field::{effective_rtl, inline_row},
    interaction::{self, FocusRingTone},
    section::{
        apply_border_inline, apply_padding_inline, provide_surface_background,
        reset_section_propagated_padding,
    },
};
use crate::{CallbackProp, NodeContent, SpacingStep, theme};
use nsh_core::{
    WebElement,
    element::{JsHost, JsIn, JsKind, JsOwned, PropEnum, PropError, TsTypes, window},
    prelude::*,
};

fn wash_bg() -> AdaptiveColor {
    theme::adaptive("astryx-background-muted", AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b))
}

/// Optional shell context allowing an inline `SideNav` to coordinate collapse/expand
/// glide and cross-fade transitions with `AppShell`.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub(crate) struct SideNavShellContext {
    pub(crate) main_ref: ElementRef,
    pub(crate) rail_ref: ElementRef,
}

/// Optional shell context allowing `MobileNav` to move focus to main when
/// closing without a visible opener.
#[derive(Clone, Copy)]
pub(crate) struct AppShellDrawerFocus {
    pub(crate) main_ref: ElementRef,
    pub(crate) skip_focus: Signal<bool>,
    pub(crate) is_drawer_empty: Memo<bool>,
}

impl AppShellDrawerFocus {
    pub(crate) fn focus_main(self) {
        self.skip_focus.set(true);
        let main = self.main_ref;
        after_answer(move || main.focus());
    }
}

/// Navigation region that can be hidden in `AppShell` while staying mounted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum AppShellHiddenRegion {
    #[prop(rename = "topNav")]
    TopNav,
    #[prop(rename = "sideNav")]
    SideNav,
}

super::theme_variant::theme_variant!(
    AppShellVariant,
    AppShellVariantMap,
    Elevated,
    Wash = "wash",
    Surface = "surface",
    Section = "section",
    Elevated = "elevated",
);
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum AppShellHeight {
    #[default]
    Fill,
    Auto,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum AppShellBreakpoint {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    #[prop(rename = "2xl")]
    TwoXl,
    None,
}
impl AppShellBreakpoint {
    fn below(self, width: f32) -> bool {
        width
            < match self {
                Self::Sm => 640.,
                Self::Md => 768.,
                Self::Lg => 1024.,
                Self::Xl => 1280.,
                Self::TwoXl => 1536.,
                Self::None => 0.,
            }
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct MobileNavConfig {
    pub has_toggle: Option<bool>,
    pub is_open: Option<bool>,
    pub on_open_change: Option<CallbackProp<bool>>,
    pub content: Option<NodeContent>,
    #[prop(default)]
    pub breakpoint: AppShellBreakpoint,
    #[prop(default)]
    pub default_is_mobile: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum AppShellMobileNav {
    Disabled,
    Config(MobileNavConfig),
    Content(NodeContent),
}
impl JsValue for AppShellMobileNav {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("false | {} | JSX.Element", MobileNavConfig::ts_type(types))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.kind() {
            JsKind::Bool if !bool::from_js(v)? => Ok(Self::Disabled),
            JsKind::Object if v.host().node(v.raw()).is_none() => {
                MobileNavConfig::from_js(v).map(Self::Config)
            }
            _ => NodeContent::from_js(v).map(Self::Content),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Disabled => false.to_js(host),
            Self::Config(c) => c.to_js(host),
            Self::Content(c) => c.to_js(host),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct AppShellProps {
    /// Surface treatment for the navigation and main area. Defaults to elevated.
    #[prop(default)]
    pub variant: Prop<AppShellVariant>,
    /// Announcement displayed above the top navigation.
    pub banner: Prop<Option<NodeContent>>,
    /// Content of the top navigation bar.
    pub top_nav: Prop<Option<NodeContent>>,
    /// Inline navigation on wide screens and drawer content on narrow screens.
    pub side_nav: Prop<Option<NodeContent>>,
    /// Disable mobile navigation, configure it or supply your own content.
    pub mobile_nav: Prop<Option<AppShellMobileNav>>,
    /// Navigation regions to hide while keeping them mounted.
    pub hidden_regions: Prop<Option<Vec<AppShellHiddenRegion>>>,
    /// Main content inset, in Astryx spacing steps.
    #[prop(default)]
    pub content_padding: Prop<SpacingStep>,
    /// Fill the available height or grow with the page.
    #[prop(default)]
    pub height: Prop<AppShellHeight>,
    /// Content of the main region.
    pub children: Prop<Children>,
}
#[derive(Clone, Copy)]
pub struct MobileShellScope {
    pub is_mobile: Memo<bool>,
    pub is_mobile_nav_open: Memo<bool>,
    pub is_mobile_nav_enabled: Memo<bool>,
    pub has_auto_toggle: Memo<bool>,
    pub mobile_nav_id: Stored<SharedString>,
    config: Memo<MobileNavConfig>,
    local: Signal<bool>,
}
impl MobileShellScope {
    fn request(self, open: bool) {
        if open && !self.is_mobile_nav_enabled.get_untracked() {
            return;
        }
        let config = self.config.get_untracked();
        if config.is_open.is_none() {
            self.local.set(open);
        }
        if let Some(cb) = config.on_open_change {
            spawn(async move {
                let _ = cb.call(open).await;
            });
        }
    }
    pub fn toggle_mobile_nav(self) {
        self.request(!self.is_mobile_nav_open.get_untracked());
    }
    pub fn open_mobile_nav(self) {
        self.request(true);
    }
    pub fn close_mobile_nav(self) {
        self.request(false);
    }
}
pub fn use_app_shell_mobile() -> MobileShellScope {
    use_context().unwrap_or_else(|| MobileShellScope {
        is_mobile: computed(|| false),
        is_mobile_nav_open: computed(|| false),
        is_mobile_nav_enabled: computed(|| false),
        has_auto_toggle: computed(|| true),
        mobile_nav_id: stored(SharedString::default()),
        config: computed(MobileNavConfig::default),
        local: signal(false),
    })
}

#[derive(Clone, Copy)]
pub(crate) struct AppShellTopNavSlot {
    in_slot: bool,
    top_nav: Prop<Option<NodeContent>>,
}

impl AppShellTopNavSlot {
    pub(crate) fn matches(self, host: nsh_core::NodeId) -> bool {
        self.top_nav
            .get()
            .as_ref()
            .is_some_and(|content| self.in_slot || contains_host(content, host))
    }
}

fn contains_host(content: &NodeContent, host: nsh_core::NodeId) -> bool {
    match content {
        NodeContent::List(children) => children.iter().any(|child| contains_host(child, host)),
        content => content.node_id() == Some(host),
    }
}

pub(crate) fn current_app_shell_top_nav_slot() -> Option<AppShellTopNavSlot> {
    use_context::<AppShellTopNavSlot>()
}

pub(crate) fn has_app_shell_top_nav_slot() -> bool {
    use_context::<AppShellTopNavSlot>()
        .is_some_and(|slot| slot.in_slot || slot.top_nav.get_untracked().is_some())
}

pub(crate) fn reset_app_shell_top_nav_slot() {
    if use_context::<AppShellTopNavSlot>().is_some() {
        provide_context(AppShellTopNavSlot {
            in_slot: false,
            top_nav: Prop::from(None),
        });
    }
}

/// Arrange navigation and page content around a responsive main region.
#[component]
pub fn AppShell(props: AppShellProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let config = computed(move || match props.mobile_nav.get() {
        Some(AppShellMobileNav::Config(c)) => c,
        _ => MobileNavConfig::default(),
    });
    let mobile = computed(move || {
        let config = config.get();
        let width = window().width.0;
        if width > 0. {
            config.breakpoint.below(width)
        } else {
            config.breakpoint != AppShellBreakpoint::None && config.default_is_mobile
        }
    });
    let local = signal(false);
    let open = computed(move || config.get().is_open.unwrap_or_else(|| local.get()));
    let is_top_nav_hidden = computed(move || {
        props.top_nav.get().is_some()
            && props
                .hidden_regions
                .get()
                .is_some_and(|regions| regions.contains(&AppShellHiddenRegion::TopNav))
    });
    let is_side_nav_hidden = computed(move || {
        props.side_nav.get().is_some()
            && props
                .hidden_regions
                .get()
                .is_some_and(|regions| regions.contains(&AppShellHiddenRegion::SideNav))
    });
    let shows_top_nav = move || props.top_nav.get().is_some() && !is_top_nav_hidden.get();
    let shows_side_nav = move || props.side_nav.get().is_some() && !is_side_nav_hidden.get();
    let drawer_has_content =
        computed(move || config.get().content.is_some() || shows_side_nav() || shows_top_nav());
    let is_drawer_empty = computed(move || !drawer_has_content.get());
    let enabled = computed(move || {
        !matches!(
            props.mobile_nav.get(),
            Some(AppShellMobileNav::Disabled | AppShellMobileNav::Content(_))
        ) && drawer_has_content.get()
    });
    let auto_toggle = computed(move || config.get().has_toggle.unwrap_or(true));
    let ctx = MobileShellScope {
        is_mobile: mobile,
        is_mobile_nav_open: open,
        is_mobile_nav_enabled: enabled,
        has_auto_toggle: auto_toggle,
        mobile_nav_id: stored(format!("astryx-drawer-{}", cx.__host()).into()),
        config,
        local,
    };
    provide_context(ctx);
    provide_context(AppShellTopNavSlot {
        in_slot: true,
        top_nav: props.top_nav,
    });
    super::scrollable_area::reset_container_padding();
    reset_section_propagated_padding();
    let main_surface_bg = computed(move || {
        if props.variant.get() == AppShellVariant::Wash {
            wash_bg()
        } else {
            theme::surface()
        }
    });
    provide_surface_background(main_surface_bg);
    super::list::provide_list_padding(|| px(0.), || px(0.));
    let fill = move || props.height.get() == AppShellHeight::Fill;
    let section = move || props.variant.get() == AppShellVariant::Section;
    let nav_bg = move || match props.variant.get() {
        AppShellVariant::Elevated | AppShellVariant::Wash => wash_bg(),
        _ => theme::surface(),
    };
    let has_header = move || {
        props.top_nav.get().is_some()
            || props.banner.get().is_some()
            || (mobile.get() && enabled.get() && auto_toggle.get())
    };
    let header_visible = move || {
        shows_top_nav()
            || props.banner.get().is_some()
            || (mobile.get() && enabled.get() && auto_toggle.get())
    };
    let sidenav_only_mobile_topbar = move || {
        mobile.get()
            && enabled.get()
            && auto_toggle.get()
            && !shows_top_nav()
            && shows_side_nav()
    };
    let header_height = signal(px(0.));
    let has_side = move || !mobile.get() && props.side_nav.get().is_some();
    let toggle = element_ref();
    let drawer = element_ref();
    let main = element_ref();
    let rail = element_ref();
    let top_nav_ref = element_ref();
    provide_context(SideNavShellContext {
        main_ref: main,
        rail_ref: rail,
    });
    let side_prev_width = stored(None::<f32>);
    let content_glide_x = signal(0.0_f32);
    let content_glide_opacity = signal(1.0_f32);
    let content_glide_snap = signal(false);
    let content_glide_seq = stored(0_u64);
    let skip_focused = signal(false);
    let skip_focus = signal(false);
    let main_focused = signal(false);
    let top_nav_focus_within = signal(false);
    let side_nav_focus_within = signal(false);
    top_nav_ref.on_focus_in(move || top_nav_focus_within.set(true));
    top_nav_ref.on_focus_out(move || top_nav_focus_within.set(false));
    rail.on_focus_in(move || side_nav_focus_within.set(true));
    rail.on_focus_out(move || side_nav_focus_within.set(false));
    let drawer_focus = AppShellDrawerFocus {
        main_ref: main,
        skip_focus,
        is_drawer_empty,
    };
    provide_context(drawer_focus);
    let prev_top_hidden = stored(is_top_nav_hidden.get_untracked());
    let prev_side_hidden = stored(is_side_nav_hidden.get_untracked());
    effect(move || {
        let top_hidden = is_top_nav_hidden.get();
        let was_top_hidden = prev_top_hidden.replace(top_hidden);
        if !was_top_hidden && top_hidden && top_nav_focus_within.get_untracked() {
            drawer_focus.focus_main();
        }
        let side_hidden = is_side_nav_hidden.get();
        let was_side_hidden = prev_side_hidden.replace(side_hidden);
        if !was_side_hidden && side_hidden && side_nav_focus_within.get_untracked() {
            drawer_focus.focus_main();
        }
    });
    let prev_drawer_has_content = stored(drawer_has_content.get_untracked());
    effect(move || {
        let has_content = drawer_has_content.get();
        let had_content = prev_drawer_has_content.replace(has_content);
        if had_content && !has_content && open.get_untracked() {
            ctx.close_mobile_nav();
            drawer_focus.focus_main();
        }
    });
    let room = signal(px(0.));
    let content_height = signal(px(0.));
    let padding = props.content_padding;
    let should_elevate_corner = move || {
        props.variant.get() == AppShellVariant::Elevated
            && !mobile.get()
            && shows_side_nav()
            && shows_top_nav()
    };
    // Keep the focusable skip link permanently at child index 0 with default z_index
    // (nsh-core physically reorders DOM children by z_index, so changing z_index on focus
    // would move the link to the end of AppShell and break Tab order). When focused, a
    // non-focusable visual mirror rendered at the end of AppShell paints it over sticky headers.
    let skip = interaction::interactive_cursor(view(), || true)
        .absolute()
        .role(AccessibilityRole::Link)
        .label("Skip to main content")
        .focusable(true)
        .on_focus(move || skip_focused.set(true))
        .on_blur(move || skip_focused.set(false))
        .style_with(move |s| {
            if skip_focused.get() {
                let s = s
                    .top(px(8.))
                    .px(px(16.))
                    .py(px(8.))
                    .bg(theme::surface())
                    .text_color(theme::text_accent())
                    .font_weight(FontWeight::SEMIBOLD)
                    .rounded(theme::radius_element())
                    .opacity(1.);
                if effective_rtl() {
                    s.right(px(8.))
                } else {
                    s.left(px(8.))
                }
            } else {
                s.top(px(0.))
                    .left(px(0.))
                    .w(px(1.))
                    .h(px(1.))
                    .overflow_hidden()
                    .opacity(0.)
            }
        })
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .on_press(move || {
            skip_focus.set(true);
            main.focus();
        })
        .child(text("Skip to main content"));
    let skip_visual_overlay = when(move || skip_focused.get(), move || {
        interaction::non_button_pointer_activate(
            interaction::interactive_cursor(view(), || true)
                .absolute()
                .z_index(10)
                .top(px(8.))
                .px(px(16.))
                .py(px(8.))
                .bg(theme::surface())
                .text_color(theme::text_accent())
                .font_weight(FontWeight::SEMIBOLD)
                .rounded(theme::radius_element())
                .accessibility_elements_hidden(true)
                .style_with(|s| {
                    let s = interaction::focus_ring_style(s, FocusRingTone::Accent);
                    if effective_rtl() {
                        s.right(px(8.))
                    } else {
                        s.left(px(8.))
                    }
                })
                .child(text("Skip to main content")),
            || false,
            move |_| {
                skip_focus.set(true);
                main.focus();
            },
        )
    });
    let body = move || {
        view()
            .p(move || padding.get().points())
            .children_each(props.children, move |child, _| {
                shell_content()
                    .padding(padding)
                    .top_nav(props.top_nav)
                    .child(if child.__is_string() {
                        text("").child(child).into_element()
                    } else {
                        child.into_element()
                    })
            })
            .on_layout(move |bounds: &Bounds<Points>| content_height.set(bounds.size.height))
    };
    let main_content = dynamic(move || {
        if fill() {
            scroll()
                .flex_1()
                .child(body())
                .element_ref(&main)
                .web_element(WebElement::Main)
                .label("Main content")
                .focusable(move || {
                    skip_focus.get()
                        || main_focused.get()
                        || content_height.get() > room.get() + px(1.)
                })
                .on_focus(move || main_focused.set(true))
                .on_blur(move || {
                    main_focused.set(false);
                    skip_focus.set(false);
                })
                .on_layout(move |bounds: &Bounds<Points>| room.set(bounds.size.height))
                .focus_visible(move |s| {
                    s.outline(px(2.))
                        .outline_offset(px(-2.))
                        .outline_color(theme::focus)
                        .rounded_tl(move || {
                            if should_elevate_corner() && !effective_rtl() {
                                theme::radius_page()
                            } else {
                                px(0.)
                            }
                        })
                        .rounded_tr(move || {
                            if should_elevate_corner() && effective_rtl() {
                                theme::radius_page()
                            } else {
                                px(0.)
                            }
                        })
                })
                .into_element()
        } else {
            view()
                .web_element(WebElement::Main)
                .label("Main content")
                .element_ref(&main)
                .focusable(move || skip_focus.get())
                .on_blur(move || skip_focus.set(false))
                .child(body())
                .into_element()
        }
    });
    // A script slot owns one native node. A top-only shell moves it between
    // the header and the sheet instead of mounting that node in two parents.
    let top_in_drawer = move || {
        mobile.get()
            && enabled.get()
            && config.get().content.is_none()
            && !shows_side_nav()
            && shows_top_nav()
            && open.get()
    };
    let drawer_node = move || matches!(props.mobile_nav.get(), Some(AppShellMobileNav::Content(_)));
    view()
        .w_full()
        .style_when(fill, |s| s.flex_1().min_h(px(0.)))
        .style_when(move || !fill(), |s| s.min_h(move || window().height))
        .bg(nav_bg)
        .text_color(theme::foreground)
        .child(skip)
        .child(when(has_header, move || {
            view()
                .web_element(WebElement::Header)
                .on_layout(move |b: &Bounds<Points>| header_height.set(b.size.height))
                .style_when(
                    move || !fill(),
                    |s| s.sticky().top(px(0.)).z_index(1).bg(nav_bg),
                )
                .style_when(move || !header_visible(), |s| s.hidden())
                .pointer_events(move || {
                    if header_visible() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !header_visible())
                .pt(move || {
                    if header_visible() {
                        cx.insets().top
                    } else {
                        px(0.)
                    }
                })
                .pl(move || {
                    if header_visible() {
                        cx.insets().left
                    } else {
                        px(0.)
                    }
                })
                .pr(move || {
                    if header_visible() {
                        cx.insets().right
                    } else {
                        px(0.)
                    }
                })
                .border_b(move || px(if section() && header_visible() { 1. } else { 0. }))
                .border_color(theme::border)
                .child(NodeContent::place(
                    props.banner,
                    cx.__host(),
                    "banner",
                    |v| v,
                ))
                .child(
                    view()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .style_when(sidenav_only_mobile_topbar, |s| {
                            s.h(px(48.)).px(px(8.)).justify_between()
                        })
                        .role(move || {
                            if sidenav_only_mobile_topbar() {
                                AccessibilityRole::Navigation
                            } else {
                                AccessibilityRole::None
                            }
                        })
                        .optional_label(move || {
                            sidenav_only_mobile_topbar()
                                .then(|| SharedString::new_static("Mobile navigation"))
                        })
                        .child(when(
                            move || mobile.get() && enabled.get() && auto_toggle.get(),
                            move || {
                                interaction::transparent_interactive_chrome(view(), || true)
                                    .role(AccessibilityRole::Button)
                                    .label("Navigation menu")
                                    .element_ref(&toggle)
                                    .accessibility_controls(Some(drawer))
                                    .accessibility_state(move || AccessibilityState {
                                        expanded: Some(open.get()),
                                        ..Default::default()
                                    })
                                    .w(px(32.))
                                    .h(px(32.))
                                    .rounded(theme::radius_element())
                                    .items_center()
                                    .justify_center()
                                    .text_color(theme::foreground)
                                    .style_with(|s| {
                                        theme::transition_colors(s, theme::MotionSpec::FAST)
                                    })
                                    .on_press(move || ctx.toggle_mobile_nav())
                                    .child(crate::icon("menu").size(crate::IconSize::Sm))
                            },
                        ))
                        .child(when(
                            move || !top_in_drawer() && props.top_nav.get().is_some(),
                            move || {
                                view()
                                    .element_ref(&top_nav_ref)
                                    .flex_1()
                                    .style_when(move || is_top_nav_hidden.get(), |s| s.hidden())
                                    .pointer_events(move || {
                                        if is_top_nav_hidden.get() {
                                            PointerEvents::None
                                        } else {
                                            PointerEvents::Auto
                                        }
                                    })
                                    .accessibility_elements_hidden(is_top_nav_hidden)
                                    .child(
                                        top_nav_slot()
                                            .host(cx.__host())
                                            .slot_key("top-nav")
                                            .content(props.top_nav),
                                    )
                            },
                        )),
                )
        }))
        .child(
            view()
                .flex_1()
                .min_h(px(0.))
                .style_with(|s| inline_row(s, effective_rtl()))
                .child(when(has_side, move || {
                    view()
                        .element_ref(&rail)
                        .web_element(WebElement::Aside)
                        .min_h(px(0.))
                        .flex_shrink_0()
                        .style_when(move || is_side_nav_hidden.get(), |s| s.hidden())
                        .pointer_events(move || {
                            if is_side_nav_hidden.get() {
                                PointerEvents::None
                            } else {
                                PointerEvents::Auto
                            }
                        })
                        .accessibility_elements_hidden(is_side_nav_hidden)
                        .on_layout(move |bounds: &Bounds<Points>| {
                            let next_w = bounds.size.width.0;
                            let prev = side_prev_width.replace(Some(next_w));
                            // Only trigger FLIP glide on discrete collapse/expand transitions
                            // (involving collapsed rail width <= 64px), not continuous drag resizing.
                            if let Some(old_w) = prev
                                && old_w > 0.
                                && next_w > 0.
                                && (old_w <= 64. || next_w <= 64.)
                                && (old_w - next_w).abs() >= 40.
                            {
                                let delta = old_w - next_w;
                                let dir = if effective_rtl() { -1. } else { 1. };
                                let seq = content_glide_seq.get() + 1;
                                content_glide_seq.replace(seq);
                                content_glide_snap.set(true);
                                if reduce_motion() {
                                    content_glide_x.set(0.);
                                    content_glide_opacity.set(0.92);
                                } else {
                                    content_glide_x.set((delta * dir).clamp(-48., 48.));
                                    content_glide_opacity.set(0.94);
                                }
                                after_answer(move || {
                                    if content_glide_seq.get() == seq {
                                        content_glide_snap.set(false);
                                        content_glide_x.set(0.);
                                        content_glide_opacity.set(1.);
                                    }
                                });
                            }
                        })
                        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::MEDIUM))
                        .style_when(
                            move || !fill(),
                            |s| {
                                s.sticky()
                                    .top(move || {
                                        if header_visible() {
                                            header_height.get()
                                        } else {
                                            px(0.)
                                        }
                                    })
                                    .h(move || {
                                        window().height
                                            - if header_visible() {
                                                header_height.get()
                                            } else {
                                                px(0.)
                                            }
                                    })
                            },
                        )
                        .style_with(move |s| {
                            let rtl = effective_rtl();
                            let inset = if rtl {
                                cx.insets().right
                            } else {
                                cx.insets().left
                            };
                            let s = apply_padding_inline(s, inset, px(0.), rtl);
                            apply_border_inline(
                                s,
                                px(0.),
                                px(if section() { 1. } else { 0. }),
                                rtl,
                            )
                        })
                        .border_color(theme::border)
                        .child(dynamic(move || {
                            props
                                .side_nav
                                .get()
                                .map(|c| c.render(cx.__host(), "side-nav"))
                        }))
                }))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .overflow_hidden()
                        .style_with(move |s| {
                            let s = if content_glide_snap.get() {
                                s.transition_none()
                            } else if reduce_motion() {
                                theme::transition_opacity(s, theme::MotionSpec::REDUCED_FADE)
                            } else {
                                theme::transition_surface(s, theme::MotionSpec::MEDIUM)
                            };
                            let s = s
                                .translate_x(px(content_glide_x.get()))
                                .opacity(content_glide_opacity.get());
                            if should_elevate_corner() {
                                if effective_rtl() {
                                    s.rounded_tr(theme::radius_page())
                                } else {
                                    s.rounded_tl(theme::radius_page())
                                }
                            } else {
                                s
                            }
                        })
                        .bg(move || main_surface_bg.get())
                        .pt(move || {
                            if header_visible() {
                                px(0.)
                            } else {
                                cx.insets().top
                            }
                        })
                        .pl(move || {
                            if !mobile.get() && shows_side_nav() && !effective_rtl() {
                                px(0.)
                            } else {
                                cx.insets().left
                            }
                        })
                        .pr(move || {
                            if !mobile.get() && shows_side_nav() && effective_rtl() {
                                px(0.)
                            } else {
                                cx.insets().right
                            }
                        })
                        .pb(move || cx.insets().bottom)
                        .child(main_content),
                ),
        )
        .child(skip_visual_overlay)
        .child(when(drawer_node, move || {
            dynamic(move || match props.mobile_nav.get() {
                Some(AppShellMobileNav::Content(c)) => Some(c.render(cx.__host(), "custom-mobile")),
                _ => None,
            })
        }))
        .child(when(
            move || mobile.get() && enabled.get() && config.get().content.is_some(),
            move || {
                dynamic(move || {
                    config
                        .get()
                        .content
                        .map(|c| c.render(cx.__host(), "configured-mobile"))
                })
            },
        ))
        .child(when(
            move || mobile.get() && enabled.get() && config.get().content.is_none(),
            move || {
                nsh_base::sheet()
                    .open(move || Some(open.get()))
                    .side(move || {
                        if effective_rtl() {
                            Placement::Right
                        } else {
                            Placement::Left
                        }
                    })
                    .accessibility_label("Navigation menu")
                    .popup_style(|s| {
                        s.w(px(320.))
                            .max_w(relative(0.85))
                            .overflow_hidden()
                            .bg(theme::surface)
                            .text_color(theme::portal_foreground)
                    })
                    .backdrop_style(|s| s.bg(theme::overlay_scrim()))
                    .on_open_change(move |ev: &nsh_base::SheetEvent| {
                        if let nsh_base::SheetEvent::OpenChange(next, _) = ev {
                            ctx.request(*next);
                        }
                    })
                    .child(super::table::layer_content({
                        let host = cx.__host();
                        move || {
                            view()
                                .native_id(&ctx.mobile_nav_id.get())
                                .element_ref(&drawer)
                                .flex_1()
                                .h(relative(1.))
                                .min_h(px(0.))
                                .min_w(px(0.))
                                .overflow_hidden()
                                .py(px(12.))
                                .px(px(10.))
                                .gap(px(8.))
                                .child(
                                    view()
                                        .flex_shrink_0()
                                        .flex_row()
                                        .justify_end()
                                        .items_center()
                                        .child(
                                            crate::icon_button(
                                                "Close menu",
                                                NodeContent::new(|| {
                                                    crate::icon("x").size(crate::IconSize::Sm)
                                                }),
                                            )
                                            .variant(crate::ButtonVariant::Ghost)
                                            .size(crate::ButtonSize::Sm)
                                            .on_click(move || ctx.close_mobile_nav()),
                                        ),
                                )
                                .child(dynamic(move || {
                                    if shows_side_nav() {
                                        props.side_nav.get().map(|side| {
                                            view()
                                                .flex_1()
                                                .min_h(px(0.))
                                                .min_w(px(0.))
                                                .overflow_hidden()
                                                .child(side.render(host, "drawer"))
                                                .into_element()
                                        })
                                    } else if top_in_drawer() {
                                        shows_top_nav().then(|| {
                                            scroll()
                                                .flex_1()
                                                .min_h(px(0.))
                                                .min_w(px(0.))
                                                .child(
                                                    top_nav_slot()
                                                        .host(host)
                                                        .slot_key("drawer")
                                                        .content(props.top_nav),
                                                )
                                                .into_element()
                                        })
                                    } else {
                                        props.side_nav.get().map(|side| {
                                            view()
                                                .hidden()
                                                .pointer_events(PointerEvents::None)
                                                .accessibility_elements_hidden(true)
                                                .child(side.render(host, "drawer"))
                                                .into_element()
                                        })
                                    }
                                }))
                        }
                    }))
            },
        ))
}

#[derive(Debug, Clone, PartialEq, Props)]
struct TopNavSlotProps {
    host: Prop<nsh_core::NodeId>,
    slot_key: Prop<SharedString>,
    content: Prop<Option<NodeContent>>,
}
#[component]
fn TopNavSlot(props: TopNavSlotProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(AppShellTopNavSlot {
        in_slot: true,
        top_nav: props.content,
    });
    let host = props.host.get_untracked();
    let key = props.slot_key.get_untracked();
    dynamic(move || {
        props
            .content
            .get()
            .map(|content| content.render(host, key.as_str()))
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
struct ShellContentProps {
    padding: Prop<SpacingStep>,
    top_nav: Prop<Option<NodeContent>>,
    children: Prop<Children>,
}
#[component]
fn ShellContent(props: ShellContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(AppShellTopNavSlot {
        in_slot: false,
        top_nav: props.top_nav,
    });
    super::list::provide_list_padding(
        move || props.padding.get().points(),
        move || props.padding.get().points(),
    );
    Children::from(props.children)
}
