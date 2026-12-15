use super::{
    action_lifecycle::OptimisticAction,
    breadcrumbs::BreadcrumbCurrent,
    collection_focus::{self, CollectionFocus},
    field::{effective_rtl, inline_row, local},
    interaction::{self, FocusRingTone, InteractiveChromeOptions},
    theme_variant::theme_variant,
};
use crate::{
    ButtonSize, ButtonVariant, CallbackProp, IconSize, LinkComponentType,
    NodeContent, SelectorItem, SelectorOptionData, SyncCallbackProp, TextColor, TextSize, TextType,
    theme,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState,
    element::{JsHost, JsIn, JsOwned, PropError, Settles, TsTypes, open_url},
    prelude::*,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum KeyedPageItem {
    Page(u32),
    EllipsisStart,
    EllipsisEnd,
}

fn localized(en: String, zh: String) -> SharedString {
    if local("en", "zh") == "zh" {
        zh.into()
    } else {
        en.into()
    }
}

theme_variant!(
    PaginationVariant,
    PaginationVariantMap,
    Pages,
    Pages = "pages",
    Count = "count",
    Compact = "compact",
    Dots = "dots",
    Input = "input",
    None = "none"
);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaginationSize {
    Sm,
    #[default]
    Md,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageRangeItem {
    Page(u32),
    Ellipsis,
}

impl JsValue for PageRangeItem {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("PageRangeItem", |_| {
            "export type PageRangeItem = number | '...';".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            Ok(Self::Page(n.max(1.) as u32))
        } else if v.as_string().as_deref() == Some("...") {
            Ok(Self::Ellipsis)
        } else {
            Err(v.expected("a page number or '...'"))
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Page(n) => (*n).to_js(h),
            Self::Ellipsis => SharedString::new_static("...").to_js(h),
        }
    }
}

/// Compute visible page numbers and ellipsis slots for a pagination bar.
pub fn generate_page_range(
    current_page: u32,
    total_pages: u32,
    sibling_count: u32,
) -> Vec<PageRangeItem> {
    if total_pages == 0 {
        return Vec::new();
    }
    let total_slots = 5 + 2 * sibling_count;
    if total_pages <= total_slots {
        return (1..=total_pages).map(PageRangeItem::Page).collect();
    }
    let left_sibling = current_page.saturating_sub(sibling_count).max(1);
    let right_sibling = current_page.saturating_add(sibling_count).min(total_pages);
    let show_left_ellipsis = left_sibling > 2;
    let show_right_ellipsis = right_sibling < total_pages.saturating_sub(1);

    let mut pages = Vec::new();
    if !show_left_ellipsis && show_right_ellipsis {
        let left_range = 3 + 2 * sibling_count;
        for p in 1..=left_range {
            pages.push(PageRangeItem::Page(p));
        }
        pages.push(PageRangeItem::Ellipsis);
        pages.push(PageRangeItem::Page(total_pages));
    } else if show_left_ellipsis && !show_right_ellipsis {
        let right_range = 3 + 2 * sibling_count;
        pages.push(PageRangeItem::Page(1));
        pages.push(PageRangeItem::Ellipsis);
        for p in (total_pages - right_range + 1)..=total_pages {
            pages.push(PageRangeItem::Page(p));
        }
    } else {
        pages.push(PageRangeItem::Page(1));
        pages.push(PageRangeItem::Ellipsis);
        for p in left_sibling..=right_sibling {
            pages.push(PageRangeItem::Page(p));
        }
        pages.push(PageRangeItem::Ellipsis);
        pages.push(PageRangeItem::Page(total_pages));
    }
    pages
}

#[module]
pub struct PaginationFunctions;

#[module(flat)]
impl PaginationFunctions {
    /// Compute visible page numbers and ellipsis slots for a pagination bar.
    pub fn generate_page_range(
        current_page: u32,
        total_pages: u32,
        sibling_count: u32,
    ) -> Vec<PageRangeItem> {
        generate_page_range(current_page, total_pages, sibling_count)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct PaginationProps {
    /// Current 1-based page number.
    #[prop(default = 1)]
    pub page: Prop<u32>,
    /// Asynchronous action invoked after onChange; holds the optimistic page while pending.
    pub change_action: Prop<Option<CallbackProp<u32, Settles>>>,
    /// Optional URL builder to render page/arrow controls as links.
    pub get_page_href: Prop<Option<SyncCallbackProp<(u32, Option<u32>), SharedString>>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    pub total_items: Prop<Option<u32>>,
    pub total_pages: Prop<Option<u32>>,
    #[prop(default)]
    pub has_more: Prop<bool>,
    pub page_size: Prop<Option<u32>>,
    #[prop(default)]
    pub page_size_options: Prop<Vec<u32>>,
    #[prop(default)]
    pub variant: Prop<PaginationVariant>,
    pub page_label: Prop<Option<SharedString>>,
    pub has_first_last: Prop<Option<bool>>,
    #[prop(default = 1)]
    pub step: Prop<u32>,
    #[prop(default = 1)]
    pub sibling_count: Prop<u32>,
    #[prop(default)]
    pub size: Prop<PaginationSize>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub label: Prop<Option<SharedString>>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum PaginationEvent {
    #[args(event)]
    Change(u32),
    #[args(event)]
    PageSizeChange(u32),
}

#[derive(Clone, Debug, PartialEq, Props)]
struct PaginationNavButtonProps {
    target: Prop<u32>,
    available: Prop<bool>,
    accessible_label: Prop<SharedString>,
    icon_name: Prop<SharedString>,
    is_disabled: Prop<bool>,
    size: Prop<PaginationSize>,
    get_page_href: Prop<Option<SyncCallbackProp<(u32, Option<u32>), SharedString>>>,
    href_page_size: Prop<Option<u32>>,
    link_as: Prop<Option<LinkComponentType>>,
    on_navigate: Prop<Option<SyncCallbackProp<u32>>>,
}

#[component]
fn PaginationNavButton(props: PaginationNavButtonProps) -> impl IntoElement {
    let disabled = computed(move || props.is_disabled.get() || !props.available.get());
    let resolved_href = signal(None::<SharedString>);
    let href_gen = stored(0u64);
    effect(move || {
        let ticket = href_gen.get().wrapping_add(1);
        href_gen.replace(ticket);
        let is_off = disabled.get();
        let target = props.target.get();
        let page_size = props.href_page_size.get();
        let getter = props.get_page_href.get();
        if is_off {
            resolved_href.set(None);
            return;
        }
        let Some(get_href) = getter else {
            resolved_href.set(None);
            return;
        };
        let res = get_href.call((target, page_size));
        spawn(async move {
            let next = match res.await {
                Ok(url) if super::valid_destination(&url) => Some(url),
                _ => None,
            };
            if href_gen.get() == ticket {
                resolved_href.try_set(next);
            }
        });
    });
    let button_size = move || match props.size.get() {
        PaginationSize::Sm => ButtonSize::Sm,
        PaginationSize::Md => ButtonSize::Md,
    };
    crate::button(props.accessible_label)
        .variant(ButtonVariant::Ghost)
        .size(button_size)
        .is_icon_only(true)
        .is_disabled(disabled)
        .icon(Some(NodeContent::new(move || {
            view()
                .items_center()
                .justify_center()
                .style_when(effective_rtl, |s| s.scale_x(-1.0))
                .child(crate::icon(props.icon_name).size(IconSize::Sm))
        })))
        .href(move || resolved_href.get())
        .link_as(props.link_as)
        .on_click(move || {
            let target = props.target.get_untracked();
            if let Some(cb) = props.on_navigate.get_untracked() {
                let _ = cb.call(target);
            }
        })
}

#[derive(Clone, Debug, PartialEq, Props)]
struct PaginationPageButtonProps {
    page: Prop<u32>,
    active: Prop<bool>,
    is_disabled: Prop<bool>,
    size: Prop<PaginationSize>,
    get_page_href: Prop<Option<SyncCallbackProp<(u32, Option<u32>), SharedString>>>,
    href_page_size: Prop<Option<u32>>,
    link_as: Prop<Option<LinkComponentType>>,
    on_navigate: Prop<Option<SyncCallbackProp<u32>>>,
}

#[component]
fn PaginationPageButton(props: PaginationPageButtonProps) -> impl IntoElement {
    let resolved_href = signal(None::<SharedString>);
    let href_gen = stored(0u64);
    effect(move || {
        let ticket = href_gen.get().wrapping_add(1);
        href_gen.replace(ticket);
        let is_off = props.is_disabled.get();
        let page = props.page.get();
        let page_size = props.href_page_size.get();
        let getter = props.get_page_href.get();
        if is_off {
            resolved_href.set(None);
            return;
        }
        let Some(get_href) = getter else {
            resolved_href.set(None);
            return;
        };
        let res = get_href.call((page, page_size));
        spawn(async move {
            let next = match res.await {
                Ok(url) if super::valid_destination(&url) => Some(url),
                _ => None,
            };
            if href_gen.get() == ticket {
                resolved_href.try_set(next);
            }
        });
    });

    let current_memo = computed(move || {
        props.active.get().then_some(AccessibilityCurrent::Page)
    });
    provide_context(BreadcrumbCurrent(current_memo));

    let is_sm = move || props.size.get() == PaginationSize::Sm;
    let min_dim = move || px(if is_sm() { 28. } else { 32. });
    let go_label = move || {
        let p = props.page.get();
        localized(format!("Go to page {p}"), format!("跳转到第 {p} 页"))
    };
    let fill = move || {
        if props.active.get() {
            theme::neutral()
        } else {
            interaction::transparent_fill()
        }
    };
    let enabled = move || !props.is_disabled.get();
    let custom_renderer = computed(move || {
        if props.is_disabled.get() || resolved_href.get().is_none() {
            return None;
        }
        super::nav_menu::custom_link_renderer(props.link_as.get())
    });

    dynamic(move || {
        if let Some(renderer) = custom_renderer.get() {
            let min_h = if is_sm() { 28. } else { 32. };
            let on_activate: Rc<dyn Fn()> = Rc::new(move || {
                let p = props.page.get_untracked();
                if let Some(cb) = props.on_navigate.get_untracked() {
                    let _ = cb.call(p);
                }
            });
            interaction::interactive_chrome(
                view()
                    .relative()
                    .min_w(min_dim)
                    .h(min_dim)
                    .px(px(8.))
                    .rounded(theme::radius_element)
                    .items_center()
                    .justify_center()
                    .bg(fill)
                    .child(
                        text(move || props.page.get().to_string())
                            .text_size(move || px(if is_sm() { 12. } else { 14. }))
                            .text_color(theme::foreground)
                            .style_with(move |s| {
                                if props.active.get() {
                                    s.font_weight(FontWeight::SEMIBOLD)
                                } else {
                                    s.font_weight(FontWeight::NORMAL)
                                }
                            }),
                    )
                    .child(dynamic(move || {
                        let Some(url) = resolved_href.get() else {
                            return view().into_element();
                        };
                        super::nav_menu::render_custom_link_overlay(
                            super::nav_menu::CustomLinkOverlay {
                                renderer: renderer.clone(),
                                host: 0,
                                key: format!("pagination-page-{}", props.page.get()),
                                href: url,
                                label: Some(go_label()),
                                target: None,
                                rel: None,
                                is_external_link: false,
                                tooltip: None,
                                min_height: min_h,
                                click_handler: None,
                                on_activate: Some(on_activate.clone()),
                                current: Some(current_memo),
                            },
                        )
                        .into_element()
                    })),
                || true,
                fill,
                InteractiveChromeOptions::default(),
            )
            .into_element()
        } else {
            interaction::interactive_chrome(
                view()
                    .role(move || {
                        if enabled() && resolved_href.get().is_some() {
                            AccessibilityRole::Link
                        } else {
                            AccessibilityRole::Button
                        }
                    })
                    .label(go_label)
                    .disabled(props.is_disabled)
                    .focusable(enabled)
                    .__link_href(move || enabled().then(|| resolved_href.get()).flatten())
                    .accessibility_state(move || AccessibilityState {
                        current: props.active.get().then_some(AccessibilityCurrent::Page),
                        ..Default::default()
                    })
                    .min_w(min_dim)
                    .h(min_dim)
                    .px(px(8.))
                    .rounded(theme::radius_element)
                    .items_center()
                    .justify_center()
                    .bg(fill)
                    .no_underline()
                    .style_with(move |s| {
                        let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                        if props.is_disabled.get() {
                            s.opacity(0.5).text_color(theme::text_disabled())
                        } else {
                            s.text_color(theme::foreground())
                        }
                    })
                    .on_press(move |press: &PressEvent| {
                        if props.is_disabled.get_untracked() {
                            return;
                        }
                        if let Some(url) = resolved_href.get_untracked()
                            && press.modifiers != Default::default()
                        {
                            let _ = open_url(url.to_string());
                            return;
                        }
                        let p = props.page.get_untracked();
                        if let Some(cb) = props.on_navigate.get_untracked() {
                            let _ = cb.call(p);
                        }
                        if let Some(url) = resolved_href.get_untracked()
                            && nsh_core::open_url::check_url(&url).is_ok()
                        {
                            let _ = open_url(url.to_string());
                        }
                    })
                    .child(
                        text(move || props.page.get().to_string())
                            .text_size(move || px(if is_sm() { 12. } else { 14. }))
                            .style_with(move |s| {
                                s.font_weight(if props.active.get() {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                            }),
                    ),
                enabled,
                fill,
                InteractiveChromeOptions {
                    overlay: true,
                    press_scale: true,
                    focus_ring: FocusRingTone::Accent,
                },
            )
            .into_element()
        }
    })
}

/// Standalone pagination controls supporting page buttons, count, compact, dots, input, and cursor modes.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    super::link::provide_link_render_host(cx.__host());
    let lifecycle = OptimisticAction::<u32>::new();
    let optimistic_page = computed(move || lifecycle.value(|| props.page.get().max(1)));
    let resolved_page_size = computed(move || props.page_size.get().unwrap_or(10).max(1));
    let href_page_size = computed(move || {
        if props.page_size.get().is_some() || !props.page_size_options.get().is_empty() {
            Some(resolved_page_size.get())
        } else {
            None
        }
    });
    let step = computed(move || props.step.get().max(1));
    let total_pages = computed(move || {
        props.total_pages.get().or_else(|| {
            props
                .total_items
                .get()
                .map(|items| items.div_ceil(resolved_page_size.get()))
        })
    });
    let hidden = computed(move || {
        props.total_items.get().is_some_and(|n| n == 0)
            || total_pages.get().is_some_and(|n| n == 0)
    });
    let has_previous = computed(move || optimistic_page.get() > 1);
    let has_next = computed(move || match total_pages.get() {
        Some(total) => optimistic_page.get() < total,
        None => props.has_more.get(),
    });
    let show_first_last = computed(move || {
        let variant = props.variant.get();
        let wanted = match variant {
            PaginationVariant::Input => props.has_first_last.get().unwrap_or(true),
            PaginationVariant::Compact => props.has_first_last.get() == Some(true),
            _ => false,
        };
        wanted && total_pages.get().is_some()
    });

    let clamp_page = move |target: u32| -> u32 {
        let lower = target.max(1);
        match total_pages.get_untracked() {
            Some(total) => lower.min(total.max(1)),
            None => lower,
        }
    };

    let navigate = move |target: u32| {
        if props.is_disabled.get_untracked() {
            return;
        }
        let target = clamp_page(target);
        cx.emit(PaginationEvent::Change(target));
        let announcement = match total_pages.get_untracked() {
            Some(total) => localized(
                format!("Page {target} of {total}"),
                format!("第 {target} 页，共 {total} 页"),
            ),
            None => localized(format!("Page {target}"), format!("第 {target} 页")),
        };
        announce_for_accessibility(announcement.to_string());
        if let Some(action) = props.change_action.get_untracked() {
            spawn(async move {
                let _ = lifecycle.run_action(target, action.call(target)).await;
            });
        }
    };

    let nav_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Pagination", "分页").into())
    };
    let on_navigate_cb = SyncCallbackProp::new(move |next: u32| navigate(next));

    let dots_focus = CollectionFocus::new();
    let dots_nav = dots_focus.clone();
    effect(move || {
        if dots_nav.focused.get().is_none() {
            return;
        }
        let rtl = effective_rtl();
        let bind_dir = |key: &'static str, step_key: &'static str| {
            let nav = dots_nav.clone();
            collection_focus::bind(key, move || {
                let rows = nav.enabled();
                let Some(at) = rows
                    .iter()
                    .position(|s| Some(*s) == nav.focused.get_untracked())
                else {
                    return;
                };
                let len = rows.len();
                let next_idx = match step_key {
                    "home" => 0,
                    "end" => len - 1,
                    "previous" => (at + len - 1) % len,
                    _ => (at + 1) % len,
                };
                let target = rows[next_idx];
                nav.take(target);
                target.focus();
                after_answer(move || target.focus());
            });
        };
        bind_dir("left", if rtl { "next" } else { "previous" });
        bind_dir("right", if rtl { "previous" } else { "next" });
        bind_dir("home", "home");
        bind_dir("end", "end");
    });

    when(
        move || !hidden.get(),
        move || {
            let dots_focus = dots_focus.clone();
            let on_navigate_first = on_navigate_cb.clone();
            let on_navigate_prev = on_navigate_cb.clone();
            let on_navigate_pages = on_navigate_cb.clone();
            let on_navigate_next = on_navigate_cb.clone();
            let on_navigate_last = on_navigate_cb.clone();
            view()
                .style_with(|s| inline_row(s, effective_rtl()))
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .role(AccessibilityRole::Navigation)
                .label(nav_label)
                .child(
                    view()
                        .style_with(|s| inline_row(s, effective_rtl()))
                        .flex_wrap()
                        .items_center()
                        .gap(px(4.))
                        .child(when(
                            move || show_first_last.get(),
                            move || {
                                pagination_nav_button()
                                    .target(1)
                                    .available(has_previous)
                                    .accessible_label(local("First page", "第一页"))
                                    .icon_name("chevronsLeft")
                                    .is_disabled(props.is_disabled)
                                    .size(props.size)
                                    .get_page_href(props.get_page_href)
                                    .href_page_size(href_page_size)
                                    .link_as(props.link_as)
                                    .on_navigate(Some(on_navigate_first.clone()))
                            },
                        ))
                        .child(
                            pagination_nav_button()
                                .target(move || optimistic_page.get().saturating_sub(step.get()).max(1))
                                .available(has_previous)
                                .accessible_label(move || {
                                    let s = step.get();
                                    if s > 1 {
                                        localized(
                                            format!("Go back {s} pages"),
                                            format!("向前翻 {s} 页"),
                                        )
                                    } else {
                                        local("Previous page", "上一页").into()
                                    }
                                })
                                .icon_name("chevronLeft")
                                .is_disabled(props.is_disabled)
                                .size(props.size)
                                .get_page_href(props.get_page_href)
                                .href_page_size(href_page_size)
                                .link_as(props.link_as)
                                .on_navigate(Some(on_navigate_prev.clone())),
                        )
                        .child(dynamic(move || {
                            let variant = props.variant.get();
                            let dots_focus = dots_focus.clone();
                            let on_navigate_pages = on_navigate_pages.clone();
                            match variant {
                                PaginationVariant::Pages => {
                                    let keyed_items = computed(move || {
                                        let Some(total) = total_pages.get() else {
                                            return Vec::new();
                                        };
                                        let current = optimistic_page.get();
                                        let raw = generate_page_range(
                                            current,
                                            total,
                                            props.sibling_count.get(),
                                        );
                                        let mut ellipsis_seen = false;
                                        raw.into_iter()
                                            .map(|item| match item {
                                                PageRangeItem::Page(p) => KeyedPageItem::Page(p),
                                                PageRangeItem::Ellipsis => {
                                                    if !ellipsis_seen {
                                                        ellipsis_seen = true;
                                                        KeyedPageItem::EllipsisStart
                                                    } else {
                                                        KeyedPageItem::EllipsisEnd
                                                    }
                                                }
                                            })
                                            .collect::<Vec<_>>()
                                    });
                                    let is_sm = move || props.size.get() == PaginationSize::Sm;
                                    view()
                                        .style_with(|s| inline_row(s, effective_rtl()))
                                        .items_center()
                                        .gap(px(4.))
                                        .child(each(
                                            move || keyed_items.get(),
                                            |item| *item,
                                            move |item_sig, _| match item_sig.get_untracked() {
                                                KeyedPageItem::EllipsisStart
                                                | KeyedPageItem::EllipsisEnd => {
                                                    let min_dim =
                                                        move || px(if is_sm() { 28. } else { 32. });
                                                    view()
                                                        .min_w(min_dim)
                                                        .min_h(min_dim)
                                                        .items_center()
                                                        .justify_center()
                                                        .accessibility_elements_hidden(true)
                                                        .style_when(props.is_disabled, |s| {
                                                            s.opacity(0.5)
                                                        })
                                                        .child(
                                                            text("…")
                                                                .text_size(move || {
                                                                    px(if is_sm() {
                                                                        12.
                                                                    } else {
                                                                        14.
                                                                    })
                                                                })
                                                                .text_color(
                                                                    theme::secondary_foreground,
                                                                ),
                                                        )
                                                        .into_element()
                                                }
                                                KeyedPageItem::Page(p) => pagination_page_button()
                                                    .page(p)
                                                    .active(move || optimistic_page.get() == p)
                                                    .is_disabled(props.is_disabled)
                                                    .size(props.size)
                                                    .get_page_href(props.get_page_href)
                                                    .href_page_size(href_page_size)
                                                    .link_as(props.link_as)
                                                    .on_navigate(Some(on_navigate_pages.clone()))
                                                    .into_element(),
                                            },
                                        ))
                                        .into_element()
                                }
                                PaginationVariant::Count => when(
                                    move || props.total_items.get().is_some(),
                                    move || {
                                        view()
                                            .style_when(props.is_disabled, |s| s.opacity(0.5))
                                            .child(
                                                crate::text(move || {
                                                    let items =
                                                        props.total_items.get().unwrap_or(0);
                                                    let ps = resolved_page_size.get();
                                                    let current = optimistic_page.get();
                                                    let start = (current - 1) * ps + 1;
                                                    let end = (current * ps).min(items);
                                                    localized(
                                                        format!("{start}-{end} of {items}"),
                                                        format!(
                                                            "第 {start}-{end} 项，共 {items} 项"
                                                        ),
                                                    )
                                                })
                                                .text_type(TextType::Body)
                                                .size(Some(TextSize::Small))
                                                .color(Some(TextColor::Secondary)),
                                            )
                                    },
                                )
                                .into_element(),
                                PaginationVariant::Compact => when(
                                    move || total_pages.get().is_some(),
                                    move || {
                                        view()
                                            .style_when(props.is_disabled, |s| s.opacity(0.5))
                                            .child(
                                                crate::text(move || {
                                                    let current = optimistic_page.get();
                                                    let total = total_pages.get().unwrap_or(1);
                                                    localized(
                                                        format!("Page {current} of {total}"),
                                                        format!("第 {current} 页 / 共 {total} 页"),
                                                    )
                                                })
                                                .text_type(TextType::Body)
                                                .size(Some(TextSize::Small))
                                                .color(Some(TextColor::Secondary)),
                                            )
                                    },
                                )
                                .into_element(),
                                PaginationVariant::Dots => {
                                    let dots_focus = dots_focus.clone();
                                    let suppress_focus_navigate = stored(None::<u32>);
                                    view()
                                        .style_with(|s| inline_row(s, effective_rtl()))
                                        .items_center()
                                        .gap(px(4.))
                                        .role(AccessibilityRole::Radiogroup)
                                        .label(local("Page indicators", "页码指示点"))
                                        .child(each(
                                            move || {
                                                let total = total_pages.get().unwrap_or(0);
                                                (1..=total).collect::<Vec<u32>>()
                                            },
                                            |p| *p,
                                            move |p_sig, _| {
                                                let p = p_sig.get_untracked();
                                                let selected =
                                                    computed(move || optimistic_page.get() == p);
                                                let disabled =
                                                    computed(move || props.is_disabled.get());
                                                let node = dots_focus.register(selected, disabled);
                                                let dot_size = move || {
                                                    px(if props.size.get() == PaginationSize::Sm {
                                                        6.
                                                    } else {
                                                        8.
                                                    })
                                                };
                                                let dot_focus = dots_focus.clone();
                                                interaction::interactive_cursor(
                                                    dots_focus
                                                        .row(node)
                                                        .size(dot_size)
                                                        .rounded_full()
                                                        .disabled(props.is_disabled)
                                                        .style_with(move |s| {
                                                            let s = theme::transition_colors(
                                                                s,
                                                                theme::MotionSpec::FAST,
                                                            )
                                                            .bg(if selected.get() {
                                                                theme::accent()
                                                            } else {
                                                                theme::neutral()
                                                            });
                                                            if props.is_disabled.get() {
                                                                s.opacity(0.5)
                                                            } else {
                                                                s
                                                            }
                                                        })
                                                        .focus_visible(|s| {
                                                            interaction::focus_ring_style(
                                                                s,
                                                                FocusRingTone::Accent,
                                                            )
                                                        })
                                                        .role(AccessibilityRole::Radio)
                                                        .accessibility_state(move || {
                                                            AccessibilityState {
                                                                checked: Some(if selected.get() {
                                                                    nsh_core::Checked::True
                                                                } else {
                                                                    nsh_core::Checked::False
                                                                }),
                                                                ..Default::default()
                                                            }
                                                        })
                                                        .label(localized(
                                                            format!("Go to page {p}"),
                                                            format!("跳转到第 {p} 页"),
                                                        ))
                                                        .on_focus(move || {
                                                            if suppress_focus_navigate.get()
                                                                == Some(p)
                                                            {
                                                                suppress_focus_navigate
                                                                    .replace(None);
                                                                return;
                                                            }
                                                            if !props.is_disabled.get_untracked()
                                                                && optimistic_page.get_untracked()
                                                                    != p
                                                            {
                                                                navigate(p);
                                                            }
                                                        })
                                                        .on_press(move |_: &PressEvent| {
                                                            if !props.is_disabled.get_untracked() {
                                                                dot_focus.take(node);
                                                                suppress_focus_navigate
                                                                    .replace(Some(p));
                                                                after_answer(move || node.focus());
                                                                navigate(p);
                                                            }
                                                        }),
                                                    move || !props.is_disabled.get(),
                                                )
                                            },
                                        ))
                                        .into_element()
                                }
                                PaginationVariant::Input => {
                                    let is_sm = move || props.size.get() == PaginationSize::Sm;
                                    view()
                                        .style_with(|s| inline_row(s, effective_rtl()))
                                        .items_center()
                                        .gap(px(4.))
                                        .child(
                                            text(move || {
                                                props
                                                    .page_label
                                                    .get()
                                                    .filter(|s| !s.trim().is_empty())
                                                    .unwrap_or_else(|| local("Page", "第").into())
                                            })
                                            .text_size(move || px(if is_sm() { 12. } else { 14. }))
                                            .text_color(theme::secondary_foreground)
                                            .style_when(props.is_disabled, |s| s.opacity(0.5)),
                                        )
                                        .child(
                                            crate::number_input()
                                                .label(local("Go to page", "跳转到页码"))
                                                .is_label_hidden(true)
                                                .value(move || Some(optimistic_page.get() as f64))
                                                .min(Some(1.))
                                                .max(move || total_pages.get().map(|t| t as f64))
                                                .step(1.)
                                                .has_number_steppers(false)
                                                .width(Some(px(64.).into()))
                                                .is_disabled(move || {
                                                    props.is_disabled.get()
                                                        || total_pages.get().is_none()
                                                })
                                                .on_change(move |v: &Option<f64>| {
                                                    if let Some(v) = *v
                                                        && v.is_finite()
                                                    {
                                                        let next = v.round().max(1.) as u32;
                                                        if next != optimistic_page.get_untracked() {
                                                            navigate(next);
                                                        }
                                                    }
                                                }),
                                        )
                                        .child(when(
                                            move || total_pages.get().is_some(),
                                            move || {
                                                text(move || {
                                                    format!(
                                                        "/ {}",
                                                        total_pages.get().unwrap_or(1)
                                                    )
                                                })
                                                .text_size(move || {
                                                    px(if is_sm() { 12. } else { 14. })
                                                })
                                                .text_color(theme::secondary_foreground)
                                                .style_when(props.is_disabled, |s| s.opacity(0.5))
                                            },
                                        ))
                                        .into_element()
                                }
                                PaginationVariant::None | PaginationVariant::Custom(_) => {
                                    view().into_element()
                                }
                            }
                        }))
                        .child(
                            pagination_nav_button()
                                .target(move || optimistic_page.get().saturating_add(step.get()))
                                .available(has_next)
                                .accessible_label(move || {
                                    let s = step.get();
                                    if s > 1 {
                                        localized(
                                            format!("Go forward {s} pages"),
                                            format!("向后翻 {s} 页"),
                                        )
                                    } else {
                                        local("Next page", "下一页").into()
                                    }
                                })
                                .icon_name("chevronRight")
                                .is_disabled(props.is_disabled)
                                .size(props.size)
                                .get_page_href(props.get_page_href)
                                .href_page_size(href_page_size)
                                .link_as(props.link_as)
                                .on_navigate(Some(on_navigate_next.clone())),
                        )
                        .child(when(
                            move || show_first_last.get(),
                            move || {
                                pagination_nav_button()
                                    .target(move || total_pages.get().unwrap_or(1))
                                    .available(has_next)
                                    .accessible_label(local("Last page", "最后一页"))
                                    .icon_name("chevronsRight")
                                    .is_disabled(props.is_disabled)
                                    .size(props.size)
                                    .get_page_href(props.get_page_href)
                                    .href_page_size(href_page_size)
                                    .link_as(props.link_as)
                                    .on_navigate(Some(on_navigate_last.clone()))
                            },
                        )),
                )
                .child(when(
                    move || !props.page_size_options.get().is_empty(),
                    move || {
                        let options = computed(move || {
                            props
                                .page_size_options
                                .get()
                                .into_iter()
                                .filter(|n| *n > 0)
                                .map(|n| {
                                    SelectorItem::Option(SelectorOptionData {
                                        value: n.to_string().into(),
                                        label: Some(n.to_string().into()),
                                        ..Default::default()
                                    })
                                })
                                .collect::<Vec<_>>()
                        });
                        view()
                            .style_with(|s| inline_row(s, effective_rtl()))
                            .items_center()
                            .gap(px(8.))
                            .child(
                                view()
                                    .style_when(props.is_disabled, |s| s.opacity(0.5))
                                    .child(
                                        crate::text(local("Items per page", "每页条数"))
                                            .text_type(TextType::Body)
                                            .size(Some(TextSize::Small))
                                            .color(Some(TextColor::Secondary)),
                                    ),
                            )
                            .child(
                                crate::selector(local("Items per page", "每页条数"))
                                    .is_label_hidden(true)
                                    .width(Some(px(80.).into()))
                                    .is_disabled(props.is_disabled)
                                    .value(move || Some(resolved_page_size.get().to_string().into()))
                                    .options(options)
                                    .on_change(Some(SyncCallbackProp::new(
                                        move |val: Option<SharedString>| {
                                            if let Some(val) = val
                                                && let Ok(n) = val.as_str().parse::<u32>()
                                                && n > 0
                                            {
                                                cx.emit(PaginationEvent::PageSizeChange(n));
                                                navigate(1);
                                            }
                                        },
                                    ))),
                            )
                    },
                ))
        },
    )
}
