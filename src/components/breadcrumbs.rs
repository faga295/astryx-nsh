use super::{
    chat::slot,
    field::{effective_rtl, inline_row, local},
    interaction::{self, FocusRingTone},
    theme_variant::theme_variant,
};
use crate::{
    ButtonClickHandler, ButtonSize, DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement,
    DropdownMenuCheckboxItemEvent, DropdownMenuCheckboxItemProps, DropdownMenuDivider,
    DropdownMenuDividerElement, DropdownMenuGroup, DropdownMenuGroupElement,
    DropdownMenuGroupProps, DropdownMenuItem, DropdownMenuItemElement, DropdownMenuItemEvent,
    DropdownMenuItemProps, DropdownMenuOption, DropdownMenuRadioGroup,
    DropdownMenuRadioGroupElement, DropdownMenuRadioGroupEvent, DropdownMenuRadioGroupProps,
    DropdownMenuRadioItem, DropdownMenuRadioItemElement, DropdownMenuRadioItemProps,
    DropdownMenuSubMenu, DropdownMenuSubMenuElement, DropdownMenuSubMenuEvent,
    DropdownMenuSubMenuProps, DropdownMenuTriggerEvent, DropdownMenuTriggerProps, IconColor,
    IconSize, LinkComponentType, LinkDestination, NodeContent, TextColor, TextType,
};

pub use super::dropdown_menu::{
    dropdown_menu_checkbox_item as breadcrumb_menu_checkbox_item,
    dropdown_menu_divider as breadcrumb_menu_divider,
    dropdown_menu_group as breadcrumb_menu_group,
    dropdown_menu_item as breadcrumb_menu_item,
    dropdown_menu_radio_group as breadcrumb_menu_radio_group,
    dropdown_menu_radio_item as breadcrumb_menu_radio_item,
    dropdown_menu_sub_menu as breadcrumb_menu_sub_menu,
};

pub type BreadcrumbMenuItem = DropdownMenuItem;
pub type BreadcrumbMenuItemProps = DropdownMenuItemProps;
pub type BreadcrumbMenuItemElement = DropdownMenuItemElement;
pub type BreadcrumbMenuItemEvent = DropdownMenuItemEvent;
pub type BreadcrumbMenuDivider = DropdownMenuDivider;
pub type BreadcrumbMenuDividerElement = DropdownMenuDividerElement;
pub type BreadcrumbMenuGroup = DropdownMenuGroup;
pub type BreadcrumbMenuGroupProps = DropdownMenuGroupProps;
pub type BreadcrumbMenuGroupElement = DropdownMenuGroupElement;
pub type BreadcrumbMenuCheckboxItem = DropdownMenuCheckboxItem;
pub type BreadcrumbMenuCheckboxItemProps = DropdownMenuCheckboxItemProps;
pub type BreadcrumbMenuCheckboxItemElement = DropdownMenuCheckboxItemElement;
pub type BreadcrumbMenuCheckboxItemEvent = DropdownMenuCheckboxItemEvent;
pub type BreadcrumbMenuRadioGroup = DropdownMenuRadioGroup;
pub type BreadcrumbMenuRadioGroupProps = DropdownMenuRadioGroupProps;
pub type BreadcrumbMenuRadioGroupElement = DropdownMenuRadioGroupElement;
pub type BreadcrumbMenuRadioGroupEvent = DropdownMenuRadioGroupEvent;
pub type BreadcrumbMenuRadioItem = DropdownMenuRadioItem;
pub type BreadcrumbMenuRadioItemProps = DropdownMenuRadioItemProps;
pub type BreadcrumbMenuRadioItemElement = DropdownMenuRadioItemElement;
pub type BreadcrumbMenuSubMenu = DropdownMenuSubMenu;
pub type BreadcrumbMenuSubMenuProps = DropdownMenuSubMenuProps;
pub type BreadcrumbMenuSubMenuElement = DropdownMenuSubMenuElement;
pub type BreadcrumbMenuSubMenuEvent = DropdownMenuSubMenuEvent;
pub type BreadcrumbMenuItemData = DropdownMenuOption;
pub type BreadcrumbMenuDividerData = DropdownMenuOption;
pub type BreadcrumbMenuSection = DropdownMenuOption;
pub type BreadcrumbMenuOption = DropdownMenuOption;
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, LineHeight,
    element::{JsHost, JsIn, JsOwned, OrderWatch, PropError, TsTypes, watch_order},
    prelude::*,
};
use std::rc::Rc;

theme_variant!(
    BreadcrumbsVariant,
    BreadcrumbsVariantMap,
    Default,
    Default = "default",
    Supporting = "supporting"
);

#[derive(Clone, Debug, PartialEq)]
pub enum BreadcrumbMenu {
    Items(Vec<DropdownMenuOption>),
    Content(NodeContent),
}
impl JsValue for BreadcrumbMenu {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("{}[] | JSX.Element", DropdownMenuOption::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.array_len()?.is_some() {
            let first = value.index(0)?;
            if first.get().is_nullish()
                || first.get().host().node(first.get().raw()).is_none()
                    && first.get().kind() == nsh_core::element::JsKind::Object
            {
                return Vec::<DropdownMenuOption>::from_js(value).map(Self::Items);
            }
        }
        NodeContent::from_js(value).map(Self::Content)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Items(items) => items.to_js(host),
            Self::Content(node) => node.to_js(host),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct BreadcrumbsProps {
    pub children: Prop<Children>,
    #[prop(default=NodeContent::from("/"))]
    pub separator: Prop<NodeContent>,
    #[prop(default)]
    pub variant: Prop<BreadcrumbsVariant>,
    pub label: Prop<Option<SharedString>>,
}
#[derive(Clone)]
struct Trail {
    props: BreadcrumbsProps,
    items: Signal<Vec<(ElementRef, Prop<Option<bool>>)>>,
    order: OrderWatch,
}
/// A named navigation landmark containing a trail of locations.
#[component]
pub fn Breadcrumbs(props: BreadcrumbsProps) -> impl IntoElement {
    let items = signal(Vec::<(ElementRef, Prop<Option<bool>>)>::new());
    let order = watch_order(
        move || {
            items
                .get_untracked()
                .iter()
                .map(|(node, _)| *node)
                .collect()
        },
        move |order| {
            let previous = items.get_untracked();
            items.set(
                order
                    .iter()
                    .filter_map(|i| previous.get(*i).copied())
                    .collect(),
            );
        },
    );
    provide_context(Trail {
        props,
        items,
        order,
    });
    view()
        .role(AccessibilityRole::Navigation)
        .text_color(crate::theme::foreground)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| local("Breadcrumb", "面包屑导航").into())
        })
        .child(
            view()
                .role(AccessibilityRole::List)
                .style_with(|s| inline_row(s, effective_rtl()))
                .flex_wrap()
                .items_center()
                .gap(px(4.))
                .child(props.children),
        )
}

#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct BreadcrumbItemProps {
    pub children: Prop<NodeContent>,
    pub href: Prop<Option<SharedString>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub is_current: Prop<Option<bool>>,
    pub start_icon: Prop<Option<NodeContent>>,
    pub menu: Prop<Option<BreadcrumbMenu>>,
    pub menu_size: Prop<Option<ButtonSize>>,
}

#[derive(Clone, Copy)]
pub(super) struct BreadcrumbCurrent(pub Memo<Option<AccessibilityCurrent>>);

#[derive(Clone, Copy)]
pub(super) struct BreadcrumbMenuTrigger {
    pub(super) is_current: Memo<bool>,
    pub(super) supporting: Memo<bool>,
}

/// A location, action or sibling menu within a breadcrumb trail.
#[component]
pub fn BreadcrumbItem(props: BreadcrumbItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    crate::theme::enable_icon_foreground_inheritance();
    let trail = use_context::<Trail>();
    let rows = trail.as_ref().map(|trail| trail.items);
    let node = element_ref();
    if let Some(trail) = &trail {
        trail
            .items
            .update(|items| items.push((node, props.is_current)));
        trail.order.invalidate();
        let trail = trail.clone();
        cleanup(move || {
            if trail.items.try_get().is_some() {
                trail
                    .items
                    .update(|items| items.retain(|(other, _)| *other != node));
                trail.order.invalidate();
            }
        });
    }
    let current = computed(move || {
        let inferred = || {
            rows.is_some_and(|rows| {
                rows.with(|items| {
                    items.last().is_some_and(|(last, _)| *last == node)
                        && !items.iter().any(|(_, flag)| flag.get() == Some(true))
                })
            })
        };
        props
            .is_current
            .get()
            .unwrap_or_else(inferred)
            .then_some(AccessibilityCurrent::Page)
    });
    provide_context(BreadcrumbCurrent(current));
    let config = trail.as_ref().map(|trail| trail.props);
    let supporting =
        computed(move || config.is_some_and(|p| p.variant.get() == BreadcrumbsVariant::Supporting));
    let is_current = computed(move || current.get().is_some());
    let host = cx.__host();
    let mobile_shell = use_context::<super::app_shell::MobileShellScope>();
    let in_mobile_drawer = move || {
        mobile_shell.is_some_and(|shell| {
            shell.is_mobile.get_untracked() && shell.is_mobile_nav_open.get_untracked()
        })
    };
    let close_drawer = move || {
        if let Some(shell) = mobile_shell
            && shell.is_mobile.get_untracked()
            && shell.is_mobile_nav_open.get_untracked()
        {
            shell.close_mobile_nav();
        }
    };
    let wrapped_click_handler = move || {
        let original = props.click_handler.get();
        if !in_mobile_drawer() {
            return original;
        }
        Some(ButtonClickHandler::new(move |event| {
            if let Some(handler) = original.clone() {
                if let Some(result) = handler.call_script_now(event.clone()) {
                    let _ = result;
                    close_drawer();
                } else {
                    let reply = handler.call(event);
                    spawn(async move {
                        let _ = reply.await;
                    });
                    close_drawer();
                }
            } else {
                close_drawer();
            }
        }))
    };
    super::link::provide_link_render_host(host);
    let content_inner = move || {
        view()
            .style_with(|s| inline_row(s, effective_rtl()))
            .items_center()
            .gap(px(4.))
            .child(slot(props.start_icon, host, "startIcon"))
            .child(dynamic(move || {
                props.children.get().render(host, "children")
            }))
    };
    let padded_content = move || view().py(px(4.)).child(content_inner());
    view()
        .element_ref(&node)
        .min_w(px(0.))
        .max_w(relative(1.))
        .style_with(|s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(4.))
        .child(when(
            move || {
                rows.is_some_and(|rows| {
                    rows.with(|items| items.first().is_some_and(|(first, _)| *first != node))
                })
            },
            move || {
                view()
                    .flex_shrink_0()
                    .py(px(4.))
                    .accessibility_elements_hidden(true)
                    .text_color(crate::theme::secondary_foreground)
                    .text_size(move || px(if supporting.get() { 12. } else { 14. }))
                    .line_height(move || {
                        LineHeight::Points(px(if supporting.get() { 16. } else { 20. }))
                    })
                    .child(dynamic(move || {
                        config.map(|p| match p.separator.get() {
                            NodeContent::Text(ref s) if s.as_ref() == "/" => text("/")
                                .style_when(effective_rtl, |st| st.scale_x(-1.0))
                                .into_element(),
                            other => other.render(host, "separator"),
                        })
                    }))
            },
        ))
        .child(dynamic(move || {
            if let Some(menu) = props.menu.get() {
                let trigger_node = element_ref();
                let render_trigger = move |trigger: &DropdownMenuTriggerProps| {
                    trigger.trigger_ref.attach(trigger_node);
                    let toggle = trigger.on_click.clone();
                    let is_open = trigger.is_menu_open;
                    let menu_panel = super::dropdown_menu::current_menu_panel_ref();
                    view()
                        .element_ref(&trigger_node)
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .label(move || props.children.get().plain_text())
                        .accessibility_controls(move || is_open.then_some(menu_panel).flatten())
                        .accessibility_state(move || AccessibilityState {
                            current: current.get(),
                            expanded: Some(is_open),
                            has_popup: true,
                            ..Default::default()
                        })
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .items_center()
                        .gap(px(4.))
                        .px(px(0.))
                        .py(px(4.))
                        .bg(AdaptiveColor::TRANSPARENT)
                        .text_size(move || px(if supporting.get() { 12. } else { 14. }))
                        .line_height(move || {
                            LineHeight::Points(px(if supporting.get() { 16. } else { 20. }))
                        })
                        .style_with(move |s| {
                            s.font_weight(if is_current.get() {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                        })
                        .text_color(move || {
                            if is_current.get() && !supporting.get() {
                                crate::theme::foreground()
                            } else {
                                crate::theme::secondary_foreground()
                            }
                        })
                        .cursor_pointer()
                        .no_underline()
                        .hover(|s| s.underline())
                        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                        .on_press(move |event: &PressEvent| {
                            toggle.call_event(Some(DropdownMenuTriggerEvent {
                                default_prevented: false,
                                detail: Some(event.clicks as f64),
                            }))
                        })
                        .child(content_inner())
                        .child(
                            crate::icon("chevronDown")
                                .size(IconSize::Xsm)
                                .color(IconColor::Inherit),
                        )
                };
                let resolved_menu_size = computed(move || {
                    match props.menu_size.get().unwrap_or(if supporting.get() {
                        ButtonSize::Sm
                    } else {
                        ButtonSize::Md
                    }) {
                        ButtonSize::Sm => crate::FieldSize::Sm,
                        ButtonSize::Md => crate::FieldSize::Md,
                        ButtonSize::Lg => crate::FieldSize::Lg,
                    }
                });
                provide_context(super::dropdown_menu::MenuSizeContext(resolved_menu_size));
                let trigger = crate::dropdown_menu()
                    .render_trigger(render_trigger)
                    .menu_width(Some(px(160.).into()));
                let menu_el = match menu {
                    BreadcrumbMenu::Items(items) => trigger
                        .items(Some(
                            items
                                .into_iter()
                                .map(|item| item.with_host(host))
                                .collect(),
                        ))
                        .into_element(),
                    BreadcrumbMenu::Content(content) => trigger
                        .children(content.with_host_scope(host, "menu"))
                        .into_element(),
                };
                return view()
                    .min_w(px(0.))
                    .max_w(relative(1.))
                    .flex_shrink(1_f32)
                    .child(menu_el)
                    .into_element();
            }
            if props.is_current.get() != Some(true)
                && (props.href.get().is_some() || props.click_handler.get().is_some())
            {
                if let Some(href) = props
                    .href
                    .get()
                    .filter(|h| super::valid_destination(h))
                    && let Some(renderer) =
                        super::nav_menu::custom_link_renderer(props.link_as.get())
                {
                    let label: SharedString = props.children.get().plain_text().into();
                    let min_h = if supporting.get() { 24. } else { 28. };
                    return view()
                        .relative()
                        .self_start()
                        .text_color(crate::theme::secondary_foreground)
                        .text_size(move || px(if supporting.get() { 12. } else { 14. }))
                        .line_height(move || {
                            LineHeight::Points(px(if supporting.get() { 16. } else { 20. }))
                        })
                        .child(padded_content())
                        .child(super::nav_menu::render_custom_link_overlay(
                            super::nav_menu::CustomLinkOverlay {
                                renderer,
                                host,
                                key: format!("breadcrumb-link:{host}"),
                                href,
                                label: (!label.is_empty()).then_some(label),
                                target: None,
                                rel: None,
                                is_external_link: false,
                                tooltip: None,
                                min_height: min_h,
                                click_handler: props.click_handler.get(),
                                on_activate: Some(Rc::new(move || {
                                    close_drawer();
                                })),
                                current: Some(current),
                            },
                        ))
                        .into_element();
                }
                return crate::link(NodeContent::new(padded_content))
                    .label(move || Some(props.children.get().plain_text().into()))
                    .href(move || props.href.get().map(LinkDestination::Path))
                    .link_as(props.link_as)
                    .click_handler(wrapped_click_handler())
                    .color(Some(TextColor::Secondary.into()))
                    .text_type(move || {
                        crate::LinkTextType::Builtin(if supporting.get() {
                            TextType::Supporting
                        } else {
                            TextType::Body
                        })
                    })
                    .into_element();
            }
            view()
                .role(AccessibilityRole::Text)
                .text_color(move || {
                    if supporting.get() {
                        crate::theme::secondary_foreground()
                    } else {
                        crate::theme::foreground()
                    }
                })
                .label(move || props.children.get().plain_text())
                .accessibility_state(move || AccessibilityState {
                    current: current.get(),
                    ..Default::default()
                })
                .text_size(move || px(if supporting.get() { 12. } else { 14. }))
                .line_height(move || {
                    LineHeight::Points(px(if supporting.get() { 16. } else { 20. }))
                })
                .style_with(move |s| {
                    s.font_weight(
                        if is_current.get()
                            || (props.href.get().is_none() && props.click_handler.get().is_none())
                        {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        },
                    )
                })
                .child(content_inner())
                .into_element()
        }))
}
