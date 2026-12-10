use super::{chat::slot, field::local, interactive_card::activate};
use crate::{
    ButtonClickHandler, ButtonSize, CallbackProp, LinkComponentType, LinkDestination, LinkTextType,
    NodeContent, ResizableRegion, ResizeController, TextColor, TextType, ThemedTextColor, theme,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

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
        let config = computed(move || match option.get() {
            Some(SideNavCollapsible::Config(c)) => c,
            _ => Default::default(),
        });
        let enabled = computed(move || {
            matches!(
                option.get(),
                Some(SideNavCollapsible::Enabled(true) | SideNavCollapsible::Config(_))
            )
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
    let expanded = move || !collapse.collapsed.get();
    view()
        .flex_row()
        .h(relative(1.))
        .min_h(px(0.))
        .flex_shrink(1.0_f32)
        .text_color(theme::foreground)
        .child(
            view()
                .h(relative(1.))
                .role(AccessibilityRole::Navigation)
                .label(move || local("Side navigation", "侧边导航"))
                .w(move || {
                    px(if expanded() {
                        region.get().map_or_else(|| width.get(), |r| r.size)
                    } else {
                        48.
                    })
                })
                .px(move || px(if expanded() { 12. } else { 6. }))
                .py(px(12.))
                .min_h(px(0.))
                .gap(px(4.))
                .child(when(
                    move || props.header.get().as_ref().is_some_and(super::chat::visible),
                    move || {
                        view()
                            .pb(px(12.))
                            .child(slot(props.header, cx.__host(), "header"))
                    },
                ))
                .child(when(expanded, move || {
                    slot(props.top_content, cx.__host(), "topContent")
                }))
                .child(scroll().flex_auto().min_h(px(0.)).child(
                    view().gap(px(2.)).child(dynamic(move || {
                        props.children.get().render(cx.__host(), "children")
                    })),
                ))
                .child(when(expanded, move || {
                    slot(props.footer, cx.__host(), "footer")
                }))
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
            view()
                .role(AccessibilityRole::Button)
                .focusable(true)
                .label(label)
                .text_color(theme::foreground)
                .min_h(move || {
                    px(if props.size.get() == Some(ButtonSize::Lg) {
                        40.
                    } else {
                        32.
                    })
                })
                .px(px(6.))
                .items_center()
                .justify_center()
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
                            crate::icon(move || {
                                if state().is_some_and(|s| s.collapsed.get())
                                    != nsh_core::element::layout_rtl()
                                {
                                    "chevronRight"
                                } else {
                                    "chevronLeft"
                                }
                            })
                            .size(crate::IconSize::Sm)
                            .into_element()
                        },
                        |v| v.render(cx.__host(), "children"),
                    )
                }))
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
    let parent = use_context::<Collapse>();
    let rail = move || parent.is_some_and(|s| s.collapsed.get());
    let group = Collapse::new(props.collapsible, computed(|| None));
    let flyout = signal(false);
    let anchor = element_ref();
    let has_children = move || props.children.get().is_some();
    let primary = move || props.href.get().is_some() || props.click_handler.get().is_some();
    let toggle = move || {
        if rail() {
            flyout.set(!flyout.get_untracked());
        } else {
            group.toggle()
        }
    };
    let name = move || props.label.get();
    theme::enable_icon_foreground_inheritance();
    let body = move || {
        view()
            .flex_row()
            .items_center()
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
                        .text_size(px(14.))
                        .line_height(LineHeight::Multiple(20. / 14.))
                        .text_color(theme::foreground)
                        .style_with(move |s| {
                            if props.is_selected.get() {
                                s.font_weight(FontWeight::MEDIUM)
                            } else {
                                s.font_weight(FontWeight::NORMAL)
                            }
                        })
                },
            ))
    };
    when(
        move || !rail() || props.icon.get().is_some(),
        move || {
            view()
                .text_color(theme::foreground)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            view()
                                .element_ref(&anchor)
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
                                .__link_href(move || {
                                    props.href.get().filter(|v| {
                                        !props.is_disabled.get() && super::valid_destination(v)
                                    })
                                })
                                .accessibility_state(move || AccessibilityState {
                                    current: props
                                        .is_selected
                                        .get()
                                        .then_some(AccessibilityCurrent::Page),
                                    expanded: (has_children() && !primary()).then(|| {
                                        if rail() {
                                            flyout.get()
                                        } else {
                                            !group.collapsed.get()
                                        }
                                    }),
                                    ..Default::default()
                                })
                                .rounded(px(8.))
                                .style_when(props.is_selected, |s| s.bg(theme::neutral))
                                .style_when(props.is_disabled, |s| s.opacity(0.5))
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
                                .focus_visible(|s| {
                                    s.outline(px(2.)).outline_color(theme::focus)
                                })
                                .min_h(move || {
                                    px(match props.size.get() {
                                        ButtonSize::Sm => 28.,
                                        ButtonSize::Md => 32.,
                                        ButtonSize::Lg => 40.,
                                    })
                                })
                                .px(move || px(if rail() { 0. } else { 8. }))
                                .py(px(4.))
                                .justify_center()
                                .on_press(move |p: &PressEvent| {
                                    if !props.is_disabled.get() {
                                        if has_children() && !primary() {
                                            toggle()
                                        } else {
                                            activate(
                                                *p,
                                                props.click_handler.get(),
                                                props
                                                    .href
                                                    .get()
                                                    .filter(|v| super::valid_destination(v)),
                                            )
                                        }
                                    }
                                })
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    if rail() && has_children() && !props.is_disabled.get() {
                                        flyout.set(true);
                                    }
                                })
                                .child(body()),
                        )
                        .child(when(
                            move || !rail(),
                            move || slot(props.end_content, cx.__host(), "endContent"),
                        ))
                        .child(when(
                            move || has_children() && primary() && (rail() || group.enabled.get()),
                            move || {
                                crate::icon_button(
                                    move || format!("{} {}", local("Toggle", "展开或收起"), name()),
                                    NodeContent::new(|| {
                                        crate::icon("chevronDown").size(crate::IconSize::Sm)
                                    }),
                                )
                                .is_disabled(props.is_disabled)
                                .on_click(toggle)
                            },
                        ))
                        .child(when(
                            move || !rail(),
                            move || slot(props.actions, cx.__host(), "actions"),
                        )),
                )
                .child(when(
                    move || !rail() && !group.collapsed.get(),
                    move || {
                        view()
                            .pl(px(12.))
                            .child(slot(props.children, cx.__host(), "children"))
                    },
                ))
                .child(when(
                    move || rail() && flyout.get() && has_children(),
                    move || {
                        nsh_core::element::overlay()
                            .anchor(&anchor)
                            .on_cancel(move || flyout.set(false))
                            .on_press_outside(move |_: &nsh_core::geometry::Point<Points>| {
                                flyout.set(false)
                            })
                            .child(super::table::layer_content({
                                let host = cx.__host();
                                move || {
                                    view()
                                        .p(px(6.))
                                        .bg(theme::surface)
                                        .text_color(theme::foreground)
                                        .child(slot(props.children, host, "flyout"))
                                }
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
            move || !props.is_header_hidden.get() && !nav.is_some_and(|n| n.collapsed.get()),
            move || {
                view()
                    .flex_row()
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
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::secondary_foreground),
                            )
                            .child(dynamic(move || {
                                props.subtitle.get().map(|s| {
                                    text(s)
                                        .text_size(px(12.))
                                        .text_color(theme::secondary_foreground)
                                })
                            })),
                    )
                    .child(slot(props.end_content, cx.__host(), "endContent"))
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
    super::link::provide_link_render_host(host);
    let nav = use_context::<Collapse>();
    let open = signal(false);
    provide_context(super::nav_menu::NavHeadingCloseScope {
        close: std::rc::Rc::new(move || open.set(false)),
    });
    let line =
        move |title: Prop<Option<SharedString>>, href: Prop<Option<LinkDestination>>, heading| {
            dynamic(move || {
                title.get().map(|t| {
                    if href.get().is_some() {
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
    let make_row = move || {
        view()
            .flex_row()
            .items_center()
            .style_when(collapsed, |s| s.w_full().justify_center())
            .gap(move || px(if collapsed() { 0. } else { 10. }))
            .child(slot(props.icon, host, "icon"))
            .child(when(
                move || !collapsed(),
                move || {
                    view()
                        .flex_1()
                        .child(line(props.superheading, props.superheading_href, false))
                        .child(line(
                            Prop::bind(move || Some(props.heading.get())),
                            props.heading_href,
                            true,
                        ))
                        .child(line(props.subheading, props.subheading_href, false))
                        .child(slot(
                            props.header_end_content,
                            host,
                            "headerEndContent",
                        ))
                },
            ))
    };
    dynamic(move || {
        if let Some(menu) = props.menu.get() {
            let label = props.heading.get();
            view()
                .style_when(collapsed, |s| s.w_full().items_center())
                .child(
                    crate::popover()
                        .is_open(move || Some(open.get()))
                        .on_open_change(move |next: &bool| open.set(*next))
                        .role(crate::PopoverRole::Dialog)
                        .label(Some(label.clone()))
                        .trigger(Some(NodeContent::new(move || {
                            let label = label.clone();
                            dynamic(move || {
                                if collapsed() {
                                    crate::button(label.clone())
                                        .variant(crate::ButtonVariant::Ghost)
                                        .is_icon_only(true)
                                        .icon(Some(NodeContent::new(move || {
                                            slot(props.icon, host, "icon")
                                        })))
                                        .into_element()
                                } else {
                                    crate::button(label.clone())
                                        .variant(crate::ButtonVariant::Ghost)
                                        .children(Some(NodeContent::new(move || {
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.))
                                                .child(make_row())
                                                .child(
                                                    crate::icon("chevronDown")
                                                        .size(crate::IconSize::Xsm),
                                                )
                                        })))
                                        .into_element()
                                }
                            })
                        })))
                        .children(Some(crate::PopoverChildren::from(NodeContent::new(
                            move || {
                                provide_context(super::nav_menu::NavHeadingCloseScope {
                                    close: std::rc::Rc::new(move || open.set(false)),
                                });
                                view().p(px(8.)).child(menu.render(host, "menu"))
                            },
                        )))),
                )
                .into_element()
        } else {
            make_row().into_element()
        }
    })
}
