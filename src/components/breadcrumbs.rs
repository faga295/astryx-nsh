use super::{chat::slot, field::local, theme_variant::theme_variant};
use crate::{
    ButtonClickHandler, ButtonSize, ButtonVariant, DropdownMenuButtonProps, DropdownMenuOption,
    LinkComponentType, LinkDestination, NodeContent, TextColor, TextType,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState,
    element::{JsHost, JsIn, JsOwned, OrderWatch, PropError, TsTypes, watch_order},
    prelude::*,
};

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
                .flex_row()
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
    let content = move || {
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .child(slot(props.start_icon, host, "startIcon"))
            .child(dynamic(move || {
                props.children.get().render(host, "children")
            }))
    };
    view()
        .element_ref(&node)
        .min_w(px(0.))
        .max_w(relative(1.))
        .flex_row()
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
                    .accessibility_elements_hidden(true)
                    .text_color(crate::theme::secondary_foreground)
                    .child(dynamic(move || {
                        config.map(|p| p.separator.get().render(host, "separator"))
                    }))
            },
        ))
        .child(dynamic(move || {
            if let Some(menu) = props.menu.get() {
                let trigger = super::dropdown_menu::breadcrumb_dropdown_menu()
                    .is_current(move || is_current.get())
                    .supporting(move || supporting.get())
                    .button(move || {
                        let raw = props.children.get();
                        let label: SharedString = raw.plain_text().into();
                        let children = match raw {
                            NodeContent::Text(_) => None,
                            other => Some(NodeContent::new(move || other.render(host, "children"))),
                        };
                        let icon = props
                            .start_icon
                            .get()
                            .filter(super::chat::visible)
                            .map(|icon| NodeContent::new(move || icon.render(host, "startIcon")));
                        Some(DropdownMenuButtonProps {
                            label,
                            children,
                            icon,
                            variant: ButtonVariant::Ghost,
                            size: props.menu_size.get().unwrap_or(if supporting.get() {
                                ButtonSize::Sm
                            } else {
                                ButtonSize::Md
                            }),
                            ..Default::default()
                        })
                    });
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
                return crate::link(NodeContent::new(content))
                    .label(move || Some(props.children.get().plain_text().into()))
                    .href(move || props.href.get().map(LinkDestination::Path))
                    .link_as(props.link_as)
                    .click_handler(props.click_handler)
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
                .text_color(crate::theme::foreground)
                .label(move || props.children.get().plain_text())
                .accessibility_state(move || AccessibilityState {
                    current: current.get(),
                    ..Default::default()
                })
                .text_size(move || px(if supporting.get() { 12. } else { 14. }))
                .font_weight(if props.is_current.get() == Some(true) {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .child(content())
                .into_element()
        }))
}
