use super::field::local;
use crate::{
    ButtonClickHandler, ButtonSize, ButtonVariant, IconSize, LinkComponentType, LinkDestination,
    LinkDownload, LinkReferrerPolicy, NodeContent, PopoverChildren, PopoverRole, SyncCallbackProp,
    theme,
};
use nsh_core::{element::ImageSrc, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TopNavRenderMode {
    #[default]
    Default,
    #[prop(rename = "mobile-bar")]
    MobileBar,
    Drawer,
}

#[derive(Clone)]
struct TopNavMegaClose(std::rc::Rc<dyn Fn()>);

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

    view()
        .w_full()
        .min_h(px(48.))
        .px(px(16.))
        .py(px(8.))
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .style_when(standalone, |s| {
            s.bg(theme::surface)
                .border_b(px(1.))
                .border_color(theme::border)
        })
        .role(AccessibilityRole::Navigation)
        .label(nav_label)
        .child(
            view()
                .flex_row()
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
                view().flex_row().items_center().gap(px(8.)).child(dynamic(move || {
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
                view().flex_row().items_center().gap(px(8.)).child(dynamic(move || {
                    props
                        .end_content
                        .get()
                        .map(|c| c.render(host, "endContent"))
                }))
            },
        ))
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
    let open = signal(false);
    provide_context(super::nav_menu::NavHeadingCloseScope {
        close: std::rc::Rc::new(move || open.set(false)),
    });

    let title_block = move || {
        let mut col = view().gap(px(1.));
        if let Some(sup) = props.superheading.get() {
            col = col.child(if let Some(href) = props.superheading_href.get() {
                crate::link(NodeContent::Text(sup))
                    .href(Some(LinkDestination::Path(href)))
                    .has_underline(false)
                    .into_element()
            } else {
                text(sup)
                    .text_size(px(11.))
                    .text_color(theme::secondary_foreground)
                    .into_element()
            });
        }
        if let Some(h) = props.heading.get() {
            col = col.child(
                if let Some(href) = props.heading_href.get()
                    && props.menu.get().is_none()
                {
                    crate::link(NodeContent::new(move || {
                        text(h.clone())
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::foreground)
                    }))
                    .href(Some(LinkDestination::Path(href)))
                    .has_underline(false)
                    .into_element()
                } else {
                    text(h)
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::foreground)
                        .into_element()
                },
            );
        }
        if let Some(sub) = props.subheading.get() {
            col = col.child(if let Some(href) = props.subheading_href.get() {
                crate::link(NodeContent::Text(sub))
                    .href(Some(LinkDestination::Path(href)))
                    .has_underline(false)
                    .into_element()
            } else {
                text(sub)
                    .text_size(px(12.))
                    .text_color(theme::secondary_foreground)
                    .into_element()
            });
        }
        col
    };

    let make_row = move || {
        view()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .child(dynamic(move || {
                props.logo.get().map(|logo| logo.render(host, "logo"))
            }))
            .child(dynamic(title_block))
            .child(dynamic(move || {
                props
                    .header_end_content
                    .get()
                    .map(|c| c.render(host, "headerEndContent"))
            }))
    };

    dynamic(move || {
        if let Some(menu) = props.menu.get() {
            let label = props
                .heading
                .get()
                .or_else(|| props.logo_label.get())
                .unwrap_or_else(|| local("Navigation menu", "导航菜单").into());
            crate::popover()
                .is_open(move || Some(open.get()))
                .on_open_change(move |next: &bool| open.set(*next))
                .role(PopoverRole::Dialog)
                .label(Some(label.clone()))
                .trigger(Some(NodeContent::new(move || {
                    crate::button(label.clone())
                        .variant(ButtonVariant::Ghost)
                        .children(Some(NodeContent::new(move || {
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(6.))
                                .child(make_row())
                                .child(crate::icon("chevronDown").size(IconSize::Xsm))
                        })))
                })))
                .children(Some(PopoverChildren::from(NodeContent::new(move || {
                    provide_context(super::nav_menu::NavHeadingCloseScope {
                        close: std::rc::Rc::new(move || open.set(false)),
                    });
                    view().p(px(8.)).child(menu.render(host, "menu"))
                }))))
                .into_element()
        } else {
            make_row().into_element()
        }
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct TopNavItemProps {
    pub label: Prop<SharedString>,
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
    let tip = move || {
        props
            .tooltip
            .get()
            .or_else(|| props.is_icon_only.get().then(|| props.label.get()))
            .unwrap_or_default()
    };

    let content = move || {
        view()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .style_with(move |s| {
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
            .child(dynamic(move || {
                props.icon.get().map(|i| i.render(host, "icon"))
            }))
            .child(when(
                move || !props.is_icon_only.get(),
                move || {
                    text(props.label)
                        .text_size(px(14.))
                        .style_with(move |s| {
                            if props.is_selected.get() {
                                s.font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::foreground())
                            } else {
                                s.text_color(theme::secondary_foreground())
                            }
                        })
                },
            ))
    };

    dynamic(move || {
        if let Some(href) = props.href.get().filter(|s| super::valid_destination(s))
            && !props.is_disabled.get()
        {
            return crate::link(NodeContent::new(content))
                .href(Some(LinkDestination::Path(href)))
                .target(props.target)
                .rel(props.rel)
                .download(props.download)
                .referrer_policy(props.referrer_policy)
                .link_as(props.link_as)
                .click_handler(props.click_handler)
                .label(move || Some(props.label.get()))
                .has_underline(false)
                .into_element();
        }
        view()
            .focusable(move || !props.is_disabled.get())
            .disabled(props.is_disabled)
            .role(AccessibilityRole::Button)
            .label(props.label)
            .tooltip(super::field::tip(tip))
            .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
            .on_press(move |p: &PressEvent| {
                if !props.is_disabled.get_untracked() {
                    super::interactive_card::activate(*p, props.click_handler.get_untracked(), None);
                }
            })
            .child(content())
            .into_element()
    })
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
    #[prop(default = 250)]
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
    let open = signal(false);
    let trigger_hovered = signal(false);
    let panel_hovered = signal(false);
    let opened_by_hover = signal(false);
    let hover_gen = signal(0u64);
    let host = cx.__host();
    let set_open = move |next: bool| {
        if !next {
            panel_hovered.set(false);
            opened_by_hover.set(false);
        }
        if open.get_untracked() != next {
            open.set(next);
            cx.emit(TopNavMenuEvent::OpenChange(next));
        }
    };
    let schedule_open = move || {
        let next_gen = hover_gen.get_untracked().wrapping_add(1);
        hover_gen.set(next_gen);
        let delay = props.delay.get_untracked();
        spawn(async move {
            if delay > 0 {
                timer(std::time::Duration::from_millis(u64::from(delay))).await;
            }
            if hover_gen.get_untracked() == next_gen && trigger_hovered.get_untracked() {
                if !open.get_untracked() {
                    opened_by_hover.set(true);
                    set_open(true);
                }
            }
        });
    };
    let schedule_close = move || {
        let next_gen = hover_gen.get_untracked().wrapping_add(1);
        hover_gen.set(next_gen);
        let delay = props.hide_delay.get_untracked();
        spawn(async move {
            if delay > 0 {
                timer(std::time::Duration::from_millis(u64::from(delay))).await;
            }
            if hover_gen.get_untracked() == next_gen
                && opened_by_hover.get_untracked()
                && !trigger_hovered.get_untracked()
                && !panel_hovered.get_untracked()
            {
                set_open(false);
            }
        });
    };

    crate::popover()
        .is_enabled(false)
        .is_open(move || Some(open.get()))
        .on_open_change(move |next: &bool| set_open(*next))
        .is_modal(false)
        .has_auto_focus(Some(false))
        .role(PopoverRole::Dialog)
        .label(move || Some(props.label.get()))
        .trigger(Some(NodeContent::new(move || {
            view()
                .self_start()
                .on_mouse_enter(move |_: &MouseEvent| {
                    trigger_hovered.set(true);
                    schedule_open();
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    trigger_hovered.set(false);
                    schedule_close();
                })
                .child(
                    crate::button(props.label)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || {
                            hover_gen.set(hover_gen.get_untracked().wrapping_add(1));
                            if open.get_untracked() {
                                if opened_by_hover.get_untracked() {
                                    opened_by_hover.set(false);
                                } else {
                                    set_open(false);
                                }
                            } else {
                                opened_by_hover.set(false);
                                set_open(true);
                            }
                        })
                        .end_content(Some(NodeContent::new(|| {
                            crate::icon("chevronDown").size(IconSize::Xsm)
                        }))),
                )
        })))
        .children(Some(PopoverChildren::from(NodeContent::new(move || {
            let list = props.items.get();
            let mut col = view()
                .min_w(px(220.))
                .p(px(6.))
                .gap(px(2.))
                .on_mouse_enter(move |_: &MouseEvent| {
                    panel_hovered.set(true);
                    hover_gen.set(hover_gen.get_untracked().wrapping_add(1));
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    panel_hovered.set(false);
                    schedule_close();
                });
            for (idx, item) in list.into_iter().enumerate() {
                let title = item.title.clone();
                let desc = item.description.clone();
                let icon_node = item.icon.clone();
                let click = item.on_click.clone();
                let close_on_select = item.has_close_on_select.unwrap_or(true);
                let body = move || {
                    view()
                        .flex_row()
                        .items_start()
                        .gap(px(8.))
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .child(icon_node.clone().map(|ic| ic.render(host, format!("item-{idx}"))))
                        .child(
                            view()
                                .gap(px(2.))
                                .child(
                                    text(title.clone())
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::foreground),
                                )
                                .child(desc.clone().map(|d| {
                                    text(d)
                                        .text_size(px(12.))
                                        .text_color(theme::secondary_foreground)
                                })),
                        )
                };
                if let Some(href) = item.href.filter(|s| super::valid_destination(s)) {
                    col = col.child(
                        crate::link(NodeContent::new(body))
                            .href(Some(LinkDestination::Path(href)))
                            .has_underline(false),
                    );
                } else {
                    let row_label = item.title;
                    col = col.child(
                        view()
                            .focusable(true)
                            .role(AccessibilityRole::Menuitem)
                            .label(row_label)
                            .rounded(px(6.))
                            .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                            .on_press(move || {
                                if let Some(cb) = click.clone() {
                                    spawn(async move {
                                        let _ = cb.call(()).await;
                                        if close_on_select {
                                            set_open(false);
                                        }
                                    });
                                } else if close_on_select {
                                    set_open(false);
                                }
                            })
                            .child(body()),
                    );
                }
            }
            col
        }))))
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
    let open = signal(false);
    let trigger_hovered = signal(false);
    let panel_hovered = signal(false);
    let opened_by_hover = signal(false);
    let hover_gen = signal(0u64);
    let host = cx.__host();
    let set_open = move |next: bool| {
        if !next {
            panel_hovered.set(false);
            opened_by_hover.set(false);
        }
        if open.get_untracked() != next {
            open.set(next);
            cx.emit(TopNavMegaMenuEvent::OpenChange(next));
        }
    };
    let schedule_open = move || {
        let next_gen = hover_gen.get_untracked().wrapping_add(1);
        hover_gen.set(next_gen);
        let delay = props.delay.get_untracked();
        spawn(async move {
            if delay > 0 {
                timer(std::time::Duration::from_millis(u64::from(delay))).await;
            }
            if hover_gen.get_untracked() == next_gen && trigger_hovered.get_untracked() {
                if !open.get_untracked() {
                    opened_by_hover.set(true);
                    set_open(true);
                }
            }
        });
    };
    let schedule_close = move || {
        let next_gen = hover_gen.get_untracked().wrapping_add(1);
        hover_gen.set(next_gen);
        let delay = props.hide_delay.get_untracked();
        spawn(async move {
            if delay > 0 {
                timer(std::time::Duration::from_millis(u64::from(delay))).await;
            }
            if hover_gen.get_untracked() == next_gen
                && opened_by_hover.get_untracked()
                && !trigger_hovered.get_untracked()
                && !panel_hovered.get_untracked()
            {
                set_open(false);
            }
        });
    };
    provide_context(TopNavMegaClose(std::rc::Rc::new(move || set_open(false))));

    crate::popover()
        .is_enabled(false)
        .is_open(move || Some(open.get()))
        .on_open_change(move |next: &bool| set_open(*next))
        .is_modal(false)
        .has_auto_focus(Some(false))
        .role(PopoverRole::Dialog)
        .label(move || Some(props.label.get()))
        .trigger(Some(NodeContent::new(move || {
            view()
                .self_start()
                .on_mouse_enter(move |_: &MouseEvent| {
                    trigger_hovered.set(true);
                    schedule_open();
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    trigger_hovered.set(false);
                    schedule_close();
                })
                .child(
                    crate::button(props.label)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || {
                            hover_gen.set(hover_gen.get_untracked().wrapping_add(1));
                            if open.get_untracked() {
                                if opened_by_hover.get_untracked() {
                                    opened_by_hover.set(false);
                                } else {
                                    set_open(false);
                                }
                            } else {
                                opened_by_hover.set(false);
                                set_open(true);
                            }
                        })
                        .end_content(Some(NodeContent::new(|| {
                            crate::icon("chevronDown").size(IconSize::Xsm)
                        }))),
                )
        })))
        .children(Some(PopoverChildren::from(NodeContent::new(move || {
            view()
                .flex_row()
                .flex_wrap()
                .p(px(16.))
                .gap(px(16.))
                .min_w(px(360.))
                .max_w(px(720.))
                .on_mouse_enter(move |_: &MouseEvent| {
                    panel_hovered.set(true);
                    hover_gen.set(hover_gen.get_untracked().wrapping_add(1));
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    panel_hovered.set(false);
                    schedule_close();
                })
                .child(
                    view()
                        .flex_1()
                        .min_w(px(200.))
                        .gap(px(6.))
                        .child(dynamic(move || {
                            props.items.get().map(|c| c.render(host, "items"))
                        })),
                )
                .child(when(
                    move || props.featured.get().is_some(),
                    move || {
                        view()
                            .w(px(240.))
                            .ps(px(12.))
                            .border_l(px(1.))
                            .border_color(theme::border)
                            .child(dynamic(move || {
                                props.featured.get().map(|c| c.render(host, "featured"))
                            }))
                    },
                ))
        }))))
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
    let close_ctx = use_context::<TopNavMegaClose>();
    let body = move || {
        view()
            .flex_row()
            .items_start()
            .gap(px(10.))
            .p(px(8.))
            .rounded(px(8.))
            .child(dynamic(move || {
                props.icon.get().map(|ic| ic.render(host, "icon"))
            }))
            .child(
                view()
                    .gap(px(2.))
                    .child(
                        text(props.title)
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::foreground),
                    )
                    .child(when(
                        move || props.description.get().is_some(),
                        move || {
                            text(move || props.description.get().unwrap_or_default())
                                .text_size(px(12.))
                                .text_color(theme::secondary_foreground)
                        },
                    )),
            )
    };

    dynamic(move || {
        if let Some(href) = props.href.get().filter(|s| super::valid_destination(s)) {
            return crate::link(NodeContent::new(body))
                .href(Some(LinkDestination::Path(href)))
                .link_as(props.link_as)
                .has_underline(false)
                .into_element();
        }
        view()
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label(props.title)
            .rounded(px(8.))
            .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
            .on_press({
                let close_ctx = close_ctx.clone();
                move || {
                    let should_close = props.has_close_on_select.get_untracked();
                    let close_fn = close_ctx.clone();
                    if let Some(cb) = props.on_click.get_untracked() {
                        spawn(async move {
                            let _ = cb.call(()).await;
                            if should_close && let Some(TopNavMegaClose(close)) = close_fn {
                                close();
                            }
                        });
                    } else if should_close && let Some(TopNavMegaClose(close)) = close_fn {
                        close();
                    }
                }
            })
            .child(body())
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
    view()
        .p(px(12.))
        .gap(px(8.))
        .rounded(px(10.))
        .bg(theme::neutral)
        .child(when(
            move || props.image.get().is_some(),
            move || {
                dynamic(move || {
                    props.image.get().map(|src| {
                        let alt = props.image_alt.get().unwrap_or_default();
                        image(src)
                            .w_full()
                            .h(px(112.))
                            .rounded(px(6.))
                            .accessibility_elements_hidden(alt.trim().is_empty())
                            .label(alt)
                    })
                })
            },
        ))
        .child(
            text(props.title)
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::foreground),
        )
        .child(when(
            move || props.description.get().is_some(),
            move || {
                text(move || props.description.get().unwrap_or_default())
                    .text_size(px(12.))
                    .text_color(theme::secondary_foreground)
            },
        ))
        .child(when(
            move || props.link_label.get().is_some() && props.link_href.get().is_some(),
            move || {
                let lbl = props.link_label.get().unwrap_or_default();
                let href = props.link_href.get().unwrap_or_default();
                crate::link(NodeContent::Text(lbl))
                    .href(Some(LinkDestination::Path(href)))
            },
        ))
        .child(dynamic(move || {
            props
                .children
                .get()
                .map(|c| c.render(host, "children"))
        }))
}
