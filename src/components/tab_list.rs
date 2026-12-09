//! Controlled navigation strips and panel tabs.
use super::collection_focus::{CollectionFocus, bind, reveal};
use crate::{ButtonClickEvent, ButtonClickHandler, NodeContent, SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityCurrent,
    element::{JsHost, JsIn, JsOwned, PropEnum, PropError, TsTypes, layout_rtl},
    prelude::*,
};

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
    /// Request a new controlled value after activation.
    #[prop(rename = "onChange")]
    pub change_handler: Prop<TabChangeHandler>,
    /// Tab and TabMenu elements.
    pub children: Prop<NodeContent>,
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
    change: Prop<TabChangeHandler>,
    focus: CollectionFocus,
    scrolling: Memo<bool>,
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
    fn surface(&self, node: ElementRef, selected: Memo<bool>) -> View {
        let (size, layout) = (self.size, self.layout);
        self.focus
            .row(node)
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .flex_shrink_0()
            .style_when(move || layout.get() == TabListLayout::Fill, |s| s.flex_1())
            .px(px(8.))
            .h(move || {
                px(match size.get() {
                    TabListSize::Sm => 28.,
                    TabListSize::Md => 32.,
                    TabListSize::Lg => 36.,
                })
            })
            .border_b(px(2.))
            .border_color(move || {
                if selected.get() {
                    theme::accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .hover(|s| s.bg(theme::neutral))
            .active(|s| s.bg(|| theme::button_pressed(theme::neutral())))
            .cursor_pointer()
            .text_color(theme::foreground)
    }
}
pub fn use_tab_list_context() -> TabListContextValue {
    use_context().expect("Tab and TabMenu must be inside a TabList")
}

/// A controlled strip of navigation items or panel tabs.
#[component]
pub fn TabList(props: TabListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let focus = CollectionFocus::new();
    let pattern = computed(move || {
        if props.role.get() == Some(AccessibilityRole::Tablist) {
            TabListPattern::Tabs
        } else {
            TabListPattern::Nav
        }
    });
    let scrolling = computed(move || props.overflow.get() != TabListOverflow::Visible);
    provide_context(TabListContextValue {
        value: props.value,
        size: props.size,
        layout: props.layout,
        pattern,
        change: props.change_handler,
        focus: focus.clone(),
        scrolling,
    });
    let group = focus.clone();
    effect(move || {
        if group.focused.get().is_none() {
            return;
        }
        let rtl = layout_rtl();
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
            bind(key, move || group.step(step, true));
        }
    });
    let padding = use_context::<super::list::ListContainerPadding>();
    let bleed = move |start| {
        if props.is_full_bleed.get() {
            padding.map_or(px(0.), |p| p.inline(start))
        } else {
            px(0.)
        }
    };
    let viewport = element_ref();
    let width = signal(0.);
    let content_width = signal(0.);
    let offset = signal(0.);
    let strip = move || {
        view()
            .flex_row()
            .items_center()
            .ps(move || px((bleed(true).0 - 8.).max(0.)))
            .pe(move || px((bleed(false).0 - 8.).max(0.)))
            .min_w(relative(1.))
            .on_layout(move |b: &Bounds<Points>| content_width.set(b.size.width.0))
            .child(dynamic(move || {
                props.children.get().render(cx.__host(), "tabs")
            }))
    };
    let arrow = move |end: bool| {
        when(
            move || {
                scrolling.get()
                    && nsh_core::element::idiom() == nsh_core::platform::Idiom::Desktop
                    && if end {
                        offset.get() + width.get() + 1. < content_width.get()
                    } else {
                        offset.get() > 1.
                    }
            },
            move || {
                view()
                    .absolute()
                    .when(end, |v| v.right(px(0.)))
                    .when(!end, |v| v.left(px(0.)))
                    .top(px(0.))
                    .bottom(px(0.))
                    .items_center()
                    .justify_center()
                    .px(px(4.))
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .role(AccessibilityRole::Button)
                    .focusable(false)
                    .label(if end { "Scroll right" } else { "Scroll left" })
                    .on_press(move || {
                        viewport.scroll_to(
                            nsh_core::geometry::point(
                                px((offset.get()
                                    + if end {
                                        0.8 * width.get()
                                    } else {
                                        -0.8 * width.get()
                                    })
                                .max(0.)),
                                px(0.),
                            ),
                            true,
                        )
                    })
                    .child(
                        crate::icon(if end { "chevronRight" } else { "chevronLeft" })
                            .size(crate::IconSize::Sm),
                    )
            },
        )
    };
    view()
        .ms(move || -bleed(true))
        .me(move || -bleed(false))
        .min_w(px(0.))
        .border_b(move || px(if props.has_divider.get() { 1. } else { 0. }))
        .border_color(theme::border)
        .role(move || props.role.get().unwrap_or(AccessibilityRole::Navigation))
        .optional_label(props.accessibility_label)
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
}
impl TabListElement {
    pub fn on_change(self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.change_handler(TabChangeHandler(SyncCallbackProp::new(move |value| {
            handler(&value)
        })))
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let child = NodeContent::element(child);
        self.children(move || NodeContent::List(vec![previous.get(), child.clone()]))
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
    ctx.surface(node, selected)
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
            ctx.focus.take(node);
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
        })
        .child(dynamic(move || {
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

#[derive(Debug, Clone, PartialEq, JsObject)]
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

/// A tab-strip trigger for a popup of mutually exclusive choices.
#[component]
pub fn TabMenu(props: TabMenuProps, cx: Scope<NoEvent>) -> impl IntoElement {
    use super::dropdown_menu::*;
    let host = cx.__host();
    provide_context(NotifyOnReselect);
    let ctx = use_tab_list_context();
    let choice = computed(move || {
        props
            .options
            .with(|options| options.iter().find(|o| o.value == ctx.value.get()).cloned())
    });
    let selected = computed(move || choice.get().is_some());
    let node = ctx.stop(selected, computed(|| false));
    let value = ctx.value;
    let change = ctx.change;
    let render = move |trigger: &DropdownMenuTriggerProps| {
        trigger.trigger_ref.attach(node);
        let toggle = trigger.on_click.clone();
        let group = ctx.focus.clone();
        ctx.surface(node, selected)
            .role(AccessibilityRole::Button)
            .label(move || choice.get().map_or_else(|| props.label.get(), |o| o.label))
            .accessibility_state(AccessibilityState {
                expanded: Some(trigger.is_menu_open),
                has_popup: true,
                ..Default::default()
            })
            .on_press(move |event: &PressEvent| {
                group.take(node);
                toggle.call_event(Some(DropdownMenuTriggerEvent {
                    default_prevented: false,
                    detail: Some(event.clicks as f64),
                }))
            })
            .child(text(move || {
                choice.get().map_or_else(|| props.label.get(), |o| o.label)
            }))
            .child(crate::icon("chevronDown").size(crate::IconSize::Xsm))
    };
    dropdown_menu().render_trigger(render).child(
        dropdown_menu_radio_group()
            .label(props.label)
            .value(move || Some(value.get()))
            .child(
                text(props.label)
                    .role(AccessibilityRole::Header)
                    .font_weight(FontWeight::SEMIBOLD)
                    .px(px(8.))
                    .py(px(4.)),
            )
            .on_change(move |v: &SharedString| change.get_untracked().notify(v.clone()))
            .child(each(
                move || props.options.get(),
                |o| o.value.clone(),
                move |option, _| {
                    dropdown_menu_radio_item()
                        .value(move || option.get().value)
                        .label(move || Some(NodeContent::from(option.get().label)))
                        .icon(move || {
                            let opt = option.get();
                            opt.icon.map(|icon| {
                                icon.with_host_scope(host, format!("tab-menu:{}", opt.value))
                            })
                        })
                },
            )),
    )
}
