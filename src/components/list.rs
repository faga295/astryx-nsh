use super::{
    button::{ButtonClickEvent, ButtonClickHandler},
    callback::CallbackProp,
    list_swipe::{ItemSwipeActions, ItemSwipeBehavior, ListItemKey, Swipe},
    node_content::NodeContent,
};
use crate::theme;
use nsh_core::{AccessibilityCurrent, LineHeight, WebElement, open_url::check_url, prelude::*};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

impl ListDensity {
    fn block_padding(self) -> f32 {
        match self {
            Self::Compact => 4.0,
            Self::Balanced => 8.0,
            Self::Spacious => 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListEdge {
    #[default]
    Padded,
    Flush,
    Outset,
    Bleed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum ListEdgeCompensation {
    Inline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListStyle {
    #[default]
    None,
    Disc,
    Decimal,
    Circle,
    Square,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ListItemAlign {
    #[default]
    Center,
    Start,
    #[prop(rename = "first-line")]
    FirstLine,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// Optional visible heading and accessible name of the collection.
    #[prop(default)]
    pub header: Prop<NodeContent>,
    /// Spacing of the rows. Defaults to balanced.
    #[prop(default)]
    pub density: Prop<ListDensity>,
    /// Inline row padding. Use flush to align row content with the header.
    pub edge: Prop<Option<ListEdge>>,
    /// Deprecated alias for edge="outset". An explicit edge takes precedence.
    pub edge_compensation: Prop<Option<ListEdgeCompensation>>,
    /// Draw a separator between adjacent items.
    #[prop(default)]
    pub has_dividers: Prop<bool>,
    /// Marker shown before each row. Defaults to none.
    #[prop(default)]
    pub list_style: Prop<ListStyle>,
    /// First number for decimal markers.
    #[prop(default = 1)]
    pub start: Prop<i32>,
    /// The rows, in reading and keyboard order.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

#[derive(Clone, Copy)]
struct ListSpacing {
    density: Prop<ListDensity>,
    edge: Memo<ListEdge>,
    has_dividers: Prop<bool>,
    container: Option<ListContainerPadding>,
}

pub(crate) fn current_list_density() -> ListDensity {
    use_context::<ListSpacing>()
        .map(|spacing| spacing.density.get())
        .unwrap_or_default()
}

pub(crate) fn provide_list_spacing(density: Prop<ListDensity>) {
    provide_context(ListSpacing {
        density,
        edge: computed(|| ListEdge::Padded),
        has_dividers: Prop::from(false),
        container: use_context::<ListContainerPadding>(),
    });
}

#[derive(Clone, Copy)]
struct ListHitAreas {
    refs: Signal<Vec<(nsh_core::NodeId, ElementRef)>>,
    rects: Signal<Vec<(nsh_core::NodeId, nsh_core::Measurement)>>,
    rows: Signal<Vec<ElementRef>>,
    order: Signal<HashMap<nsh_core::NodeId, u32>>,
    generation: Signal<u64>,
}
impl ListHitAreas {
    fn refresh(self) {
        self.generation.update(|current| *current += 1);
        let generation = self.generation.get_untracked();
        let references = self.refs.get();
        let row_references = self.rows.get();
        spawn(async move {
            let mut measured_rows = Vec::with_capacity(references.len());
            for (id, reference) in references {
                if let Some(measured) = reference.measure().await {
                    measured_rows.push((id, reference.node(), measured));
                }
            }
            let mut measured_wrappers = Vec::with_capacity(row_references.len());
            let mut live_wrappers = Vec::with_capacity(row_references.len());
            for reference in row_references {
                if reference.node().is_none() {
                    continue;
                }
                if let Some(measured) = reference.measure().await {
                    measured_wrappers.push(measured);
                    live_wrappers.push(reference);
                }
            }
            if self.generation.get_untracked() != generation {
                return;
            }
            if live_wrappers.len() != self.rows.with(Vec::len) {
                self.rows.try_set(live_wrappers);
            }
            let rects: Vec<_> = measured_rows
                .iter()
                .map(|(id, _, measured)| (*id, measured.clone()))
                .collect();
            measured_rows.sort_by(|(_, _, a), (_, _, b)| {
                a.page
                    .y
                    .0
                    .total_cmp(&b.page.y.0)
                    .then_with(|| a.page.x.0.total_cmp(&b.page.x.0))
            });
            let order = measured_rows
                .iter()
                .enumerate()
                .map(|(rank, (id, _, measured))| {
                    let cx = measured.page.x.0 + measured.frame.size.width.0 / 2.;
                    let cy = measured.page.y.0 + measured.frame.size.height.0 / 2.;
                    let preceding_wrappers = measured_wrappers
                        .iter()
                        .filter(|wrapper| {
                            let wx = wrapper.page.x.0;
                            let wy = wrapper.page.y.0;
                            let contains = cx >= wx
                                && cx <= wx + wrapper.frame.size.width.0
                                && cy >= wy
                                && cy <= wy + wrapper.frame.size.height.0;
                            !contains
                                && (wy < measured.page.y.0 - 0.5
                                    || ((wy - measured.page.y.0).abs() <= 0.5
                                        && wx < measured.page.x.0 - 0.5))
                        })
                        .count() as u32;
                    (*id, rank as u32 + preceding_wrappers)
                })
                .collect();
            self.order.try_set(order);
            self.rects.try_set(rects);
        });
    }

    fn available(self, host: nsh_core::NodeId, wanted: f32) -> (f32, f32) {
        self.rects.with(|rects| {
            let Some((_, own)) = rects.iter().find(|(id, _)| *id == host) else {
                return (0., 0.);
            };
            let (mut top, mut bottom) = (wanted, wanted);
            let own_end = own.page.y.0 + own.frame.size.height.0;
            for (id, other) in rects {
                if *id == host
                    || other.page.x.0 >= own.page.x.0 + own.frame.size.width.0
                    || other.page.x.0 + other.frame.size.width.0 <= own.page.x.0
                {
                    continue;
                }
                let other_end = other.page.y.0 + other.frame.size.height.0;
                if other_end <= own.page.y.0 {
                    top = top.min(((own.page.y.0 - other_end) / 2.).max(0.));
                } else if other.page.y.0 >= own_end {
                    bottom = bottom.min(((other.page.y.0 - own_end) / 2.).max(0.));
                }
            }
            (top, bottom)
        })
    }
}

impl ListSpacing {
    fn inline_padding(self) -> f32 {
        match self.edge.get() {
            ListEdge::Flush => 0.0,
            ListEdge::Padded | ListEdge::Outset | ListEdge::Bleed
                if self.density.get() == ListDensity::Spacious =>
            {
                12.0
            }
            ListEdge::Padded | ListEdge::Outset | ListEdge::Bleed => 8.0,
        }
    }
}

/// Padding shared by Astryx containers with their descendant lists.
#[derive(Clone, Copy)]
pub(crate) struct ListContainerPadding {
    start: Memo<Points>,
    end: Memo<Points>,
}

impl ListContainerPadding {
    pub(crate) fn inline(self, start: bool) -> Points {
        if start {
            self.start.get()
        } else {
            self.end.get()
        }
    }
}

pub(crate) fn provide_list_padding(
    start: impl Fn() -> Points + 'static,
    end: impl Fn() -> Points + 'static,
) {
    provide_context(ListContainerPadding {
        start: computed(start),
        end: computed(end),
    });
}

impl ListSpacing {
    fn container_padding(self, start: bool) -> f32 {
        self.container.map_or(0., |p| {
            if start {
                p.start.get().0
            } else {
                p.end.get().0
            }
        })
    }

    fn outset(self, start: bool) -> f32 {
        let padding = self.container_padding(start);
        match self.edge.get() {
            ListEdge::Outset => padding.min(self.inline_padding()),
            ListEdge::Bleed => padding,
            _ => 0.,
        }
    }

    fn row_padding(self, start: bool) -> f32 {
        if self.edge.get() == ListEdge::Bleed && self.container.is_some() {
            self.inline_padding().max(self.container_padding(start))
        } else {
            self.inline_padding()
        }
    }
}

/// A named collection with optional separators and markers.
#[component]
pub fn List(props: ListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(ListMarkerInfo {
        style: props.list_style,
        start: props.start,
        width: signal(0.0_f32),
    });
    provide_context(ListHitAreas {
        refs: signal(Vec::new()),
        rects: signal(Vec::new()),
        rows: signal(Vec::new()),
        order: signal(HashMap::new()),
        generation: signal(0_u64),
    });
    provide_context(ListSpacing {
        density: props.density,
        edge: computed(move || {
            props.edge.get().unwrap_or_else(|| {
                if props.edge_compensation.get().is_some() {
                    ListEdge::Outset
                } else {
                    ListEdge::Padded
                }
            })
        }),
        has_dividers: props.has_dividers,
        container: use_context::<ListContainerPadding>(),
    });
    provide_context(props.clone());
    list_projection().child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

#[derive(Debug, Clone, PartialEq, Props)]
struct ListProjectionProps {
    children: Prop<Children>,
}

#[component]
fn ListProjection(projection: ListProjectionProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let props = use_context::<ListProps>().expect("List provides its layout");
    super::list_swipe::provide_swipe_group();
    let hit_areas = use_context::<ListHitAreas>().expect("List provides hit areas");
    let marker_info = use_context::<ListMarkerInfo>().expect("List provides marker info");
    let spacing = use_context::<ListSpacing>().expect("List provides spacing");
    let host = cx.__host();
    let header_ref = element_ref();
    let header_text = signal(None::<SharedString>);
    let refresh_header = move || {
        spawn(async move {
            let value = header_ref.text_content().await;
            header_text.set((!value.is_empty()).then(|| value.into()));
        });
    };
    after_answer(refresh_header);

    view()
        .child(when(
            move || {
                !matches!(
                    props.header.get(),
                    NodeContent::Empty | NodeContent::Bool(_)
                )
            },
            move || {
                view()
                    .element_ref(&header_ref)
                    .on_layout(move |_: &Bounds<Points>| refresh_header())
                    .mb(px(8.))
                    .child(dynamic(move || props.header.get().render(host, "header")))
            },
        ))
        .child(
            view()
                .role(AccessibilityRole::List)
                .optional_label(move || {
                    let plain = props.header.get().plain_text();
                    if plain.is_empty() {
                        header_text.get()
                    } else {
                        Some(plain.into())
                    }
                })
                .web_element(if props.list_style.get_untracked() == ListStyle::Decimal {
                    WebElement::Ol
                } else {
                    WebElement::Ul
                })
                .ms(move || px(-spacing.outset(true)))
                .me(move || px(-spacing.outset(false)))
                .gap(move || px(if props.has_dividers.get() { 0. } else { 2. }))
                .children_each(projection.children, move |child, at| {
                    let index = Prop::bind(move || at.index() as u32);
                    let fallback = move || {
                        marker_info.style.get() != ListStyle::None
                            && !hit_areas
                                .order
                                .get()
                                .values()
                                .any(|claimed| *claimed == at.index() as u32)
                    };
                    let row_ref = element_ref();
                    hit_areas.rows.update(|refs| {
                        if !refs.iter().any(|existing| *existing == row_ref) {
                            refs.push(row_ref);
                        }
                    });
                    view()
                        .element_ref(&row_ref)
                        .on_layout(move |_: &Bounds<Points>| hit_areas.refresh())
                        .web_element(WebElement::Li)
                        .border_b(move || {
                            px(if props.has_dividers.get() && !at.is_last() {
                                1.0
                            } else {
                                0.0
                            })
                        })
                        .border_b_color(theme::border)
                        .flex_row()
                        .items_center()
                        .gap(move || px(if fallback() { 8. } else { 0. }))
                        .child(when(fallback, move || {
                            view()
                                .test_id("astryx-list-fallback-marker")
                                .child(render_list_marker(marker_info, index))
                        }))
                        .child(view().flex_1().min_w(px(0.)).child(child))
                }),
        )
}

#[derive(Clone, Copy)]
struct ListMarkerInfo {
    style: Prop<ListStyle>,
    start: Prop<i32>,
    width: Signal<f32>,
}


fn render_list_marker(info: ListMarkerInfo, index: Prop<u32>) -> AnyElement {
    dynamic(move || {
        let style = info.style.get();
        if style == ListStyle::None {
            return view().into_element();
        }
        match style {
            ListStyle::Disc | ListStyle::Circle | ListStyle::Square => {
                let dot = view().size(px(6.)).flex_shrink_0();
                let dot = match style {
                    ListStyle::Disc => dot.rounded_full().bg(theme::foreground()),
                    ListStyle::Circle => dot
                        .rounded_full()
                        .border_1()
                        .border_color(theme::foreground()),
                    ListStyle::Square => dot.bg(theme::foreground()),
                    _ => dot,
                };
                view()
                    .w(px(16.))
                    .flex_shrink_0()
                    .self_start()
                    .pt(px(7.))
                    .items_center()
                    .justify_center()
                    .accessibility_elements_hidden(true)
                    .child(dot)
                    .into_element()
            }
            ListStyle::Decimal => {
                let width = info.width;
                view()
                    .flex_shrink_0()
                    .self_start()
                    .whitespace_nowrap()
                    .style_with(move |s| {
                        s.min_w(px(16.))
                            .w(px(width.get().max(16.)))
                            .items_center()
                            .justify_end()
                    })
                    .child(
                        view()
                            .on_layout(move |bounds: &Bounds<Points>| {
                                let measured = bounds.size.width.0.ceil();
                                if measured > width.get_untracked() + 0.5 {
                                    width.set(measured);
                                }
                            })
                            .child(
                                text(move || {
                                    format!(
                                        "{}.",
                                        i64::from(info.start.get()) + i64::from(index.get())
                                    )
                                })
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::MEDIUM)
                                .tabular_nums()
                                .text_color(theme::foreground())
                                .whitespace_nowrap(),
                            ),
                    )
                    .into_element()
            }
            ListStyle::None => view().into_element(),
        }
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Visible text or custom content; its text supplies the accessible name.
    #[prop(default)]
    pub label: Prop<NodeContent>,
    /// Supporting text shown below the label.
    #[prop(default)]
    pub description: Prop<NodeContent>,
    /// Content before the label, such as an avatar or icon.
    pub start_content: Prop<Option<NodeContent>>,
    /// Content after the label, such as a badge or shortcut.
    pub end_content: Prop<Option<NodeContent>>,
    /// Alignment of the leading and trailing content.
    #[prop(default)]
    pub align: Prop<ListItemAlign>,
    /// Called before link navigation. Synchronous preventDefault cancels navigation.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Whether the row is disabled. Takes precedence over the legacy disabled alias.
    pub is_disabled: Prop<Option<bool>>,
    /// Whether this is the selected row. Takes precedence over the legacy selected alias.
    pub is_selected: Prop<Option<bool>>,
    /// Identity passed to shared swipe action handlers.
    pub item_key: Prop<Option<ListItemKey>>,
    /// A reusable definition from createSwipe; takes precedence over swipeActions.
    pub swipe: Prop<Option<Swipe>>,
    /// Compatibility action configuration.
    pub swipe_actions: Prop<Option<ItemSwipeActions>>,
    /// Compatibility behavior; a swipe definition owns its own behavior.
    #[prop(default)]
    pub swipe_behavior: Prop<ItemSwipeBehavior>,
    /// Make the row a button that emits the legacy onPress event.
    #[prop(default)]
    pub interactive: Prop<bool>,
    /// A destination. Absolute URLs open through NSH; handle app paths in onPress.
    pub href: Prop<Option<SharedString>>,
    /// Keep an action visible while suppressing its activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The current item, controlled by the application.
    #[prop(default)]
    pub selected: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListItemEvent {
    /// An enabled action was activated by the pointer or keyboard.
    Press,
}

/// A static row, button or link inside a List.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ListItemEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let host = cx.__host();
    let spacing = use_context::<ListSpacing>().unwrap_or(ListSpacing {
        density: Prop::from(ListDensity::Balanced),
        edge: computed(|| ListEdge::Padded),
        has_dividers: Prop::from(false),
        container: None,
    });
    let marker_info = use_context::<ListMarkerInfo>();
    let href = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let disabled = move || {
        props
            .is_disabled
            .get()
            .unwrap_or_else(|| props.disabled.get())
    };
    let selected = move || {
        props
            .is_selected
            .get()
            .unwrap_or_else(|| props.selected.get())
    };
    let actionable = move || {
        props.click_handler.get().is_some() || props.interactive.get() || href.get().is_some()
    };
    let label_ref = element_ref();
    let description_ref = element_ref();
    let accessible_label = signal(SharedString::default());
    let accessible_description = signal(None::<SharedString>);
    let refresh_label = move || {
        spawn(async move {
            let label = label_ref.text_content().await;
            let value = description_ref.text_content().await;
            batch(|| {
                accessible_description.set((!value.is_empty()).then(|| value.into()));
                accessible_label.set(label.into());
            });
        });
    };
    after_answer(refresh_label);
    let native = platform_name() != "web";
    let row_height = signal(px(44.));
    let row_ref = element_ref();
    let hit_areas = use_context::<ListHitAreas>();
    let marker_index = Prop::bind(move || {
        hit_areas
            .and_then(|areas| areas.order.get().get(&host).copied())
            .unwrap_or(0)
    });
    if let Some(areas) = hit_areas {
        areas.refs.update(|refs| refs.push((host, row_ref)));
        cleanup(move || {
            if let Some(mut refs) = areas.refs.try_get() {
                refs.retain(|(id, _)| *id != host);
                areas.refs.try_set(refs);
            }
            if let Some(mut rects) = areas.rects.try_get() {
                rects.retain(|(id, _)| *id != host);
                areas.rects.try_set(rects);
            }
            if let Some(mut order) = areas.order.try_get() {
                order.remove(&host);
                areas.order.try_set(order);
            }
        });
    }
    let fill = move || {
        if selected() {
            theme::accent_muted()
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let desc_color = move || {
        if selected() {
            theme::secondary_foreground_elevated()
        } else {
            theme::secondary_foreground()
        }
    };

    let has_swipe =
        computed(move || props.swipe.get().is_some() || props.swipe_actions.get().is_some());
    dynamic(move || {
        let action = actionable();
        let row = view()
            .flex_row()
            .items_center()
            .style_when(
                move || props.align.get() == ListItemAlign::Start,
                |s| s.items_start(),
            )
            .style_when(
                move || props.align.get() == ListItemAlign::FirstLine,
                |s| s.items_baseline(),
            )
            .gap(px(8.))
            .ps(move || px(spacing.row_padding(true)))
            .pe(move || px(spacing.row_padding(false)))
            .py(move || px(spacing.density.get().block_padding()))
            .rounded(move || {
                if spacing.has_dividers.get()
                    || (spacing.edge.get() == ListEdge::Bleed && spacing.container.is_some())
                {
                    px(0.)
                } else {
                    theme::radius_element()
                }
            })
            .style_with(|s| {
                theme::transition_colors(
                    s,
                    theme::MotionSpec::new(theme::DURATION_FAST_MIN, theme::EASE_STANDARD),
                )
            })
            .text_color(theme::foreground)
            .bg(fill)
            .element_ref(&row_ref)
            .on_layout(move |bounds: &Bounds<Points>| {
                row_height.set(bounds.size.height);
                if let Some(areas) = hit_areas {
                    areas.refresh();
                }
            })
            .accessibility_state(move || AccessibilityState {
                disabled: disabled(),
                selected: native && selected(),
                current: selected().then_some(AccessibilityCurrent::True),
                ..AccessibilityState::default()
            })
            .when(action, |v| {
                v.role(move || {
                    if href.get().is_some() {
                        AccessibilityRole::Link
                    } else {
                        AccessibilityRole::Button
                    }
                })
                .label(move || {
                    let plain = props.label.get().plain_text();
                    if plain.is_empty() {
                        accessible_label.get()
                    } else {
                        plain.into()
                    }
                })
                .optional_accessibility_description(move || {
                    let plain = props.description.get().plain_text();
                    if plain.is_empty() {
                        accessible_description.get()
                    } else {
                        Some(plain.into())
                    }
                })
                .on_focus(refresh_label)
                .focusable(true)
                .disabled(disabled)
                .hit_slop(move || {
                    use nsh_core::{EdgeInsets, element::idiom, platform::Idiom};
                    let block = if !disabled() && matches!(idiom(), Idiom::Phone | Idiom::Pad) {
                        ((44. - row_height.get().0) / 2.).max(0.)
                    } else {
                        0.
                    };
                    let (top, bottom) =
                        hit_areas.map_or((block, block), |areas| areas.available(host, block));
                    EdgeInsets {
                        top: px(top),
                        bottom: px(bottom),
                        left: px(0.),
                        right: px(0.),
                    }
                })
                .__link_href(move || (!disabled()).then(|| href.get()).flatten())
                .style_when(move || !disabled(), |s| s.cursor_pointer())
                .hover(move |s| {
                    s.bg(move || {
                        if disabled() {
                            fill()
                        } else {
                            theme::button_hover(fill())
                        }
                    })
                })
                .active(move |s| {
                    s.bg(move || {
                        if disabled() {
                            fill()
                        } else {
                            theme::button_pressed(fill())
                        }
                    })
                })
                .focus_visible(|s| {
                    s.outline(px(2.))
                        .outline_offset(px(-2.))
                        .outline_color(theme::focus)
                })
                .style_when(disabled, |s| s.opacity(0.5))
                .on_press(move |press: &PressEvent| {
                    if disabled() {
                        return;
                    }
                    let href = href.get_untracked();
                    let navigate = move || {
                        if let Some(url) = href
                            && check_url(&url).is_ok()
                        {
                            drop(open_url(url.to_string()));
                        }
                    };
                    if let Some(handler) = props.click_handler.get_untracked() {
                        let event = ButtonClickEvent::new(*press);
                        let handled = event.dispatch_to(&handler);
                        spawn(async move {
                            if let Err(error) = handled.await {
                                eprintln!("ListItem onClick: {error}");
                            }
                            if !event.action_prevented() {
                                navigate();
                            }
                        });
                    } else {
                        navigate();
                    }
                    cx.emit(ListItemEvent::Press);
                })
            })
            .child(dynamic(move || {
                let Some(info) = marker_info else {
                    return view().into_element();
                };
                if info.style.get() == ListStyle::None {
                    return view().into_element();
                }
                view()
                    .test_id("astryx-list-item-marker")
                    .child(render_list_marker(info, marker_index))
                    .into_element()
            }))
            .child(when(
                move || props.start_content.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .child(when(
                            move || props.align.get() == ListItemAlign::FirstLine,
                            || {
                                text("\u{200b}")
                                    .w(px(0.))
                                    .text_size(px(14.))
                                    .accessibility_elements_hidden(true)
                            },
                        ))
                        .child(NodeContent::place(
                            props.start_content,
                            host,
                            "start",
                            |slot| slot.flex_shrink_0(),
                        ))
                },
            ))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        view()
                            .element_ref(&label_ref)
                            .text_size(px(14.))
                            .line_height(LineHeight::Points(px(20.)))
                            .style_with(move |s| {
                                s.font_weight(if selected() {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                            })
                            .on_layout(move |_: &Bounds<Points>| refresh_label())
                            .child(dynamic(move || {
                                render_label(props.label.get(), host, "label")
                            })),
                    )
                    .child(when(
                        move || {
                            !matches!(
                                props.description.get(),
                                NodeContent::Empty | NodeContent::Bool(_)
                            )
                        },
                        move || {
                            view()
                                .element_ref(&description_ref)
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(20.)))
                                .style_with(move |s| {
                                    s.font_weight(if selected() {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                })
                                .text_color(desc_color)
                                .on_layout(move |_: &Bounds<Points>| refresh_label())
                                .child(dynamic(move || {
                                    render_label(props.description.get(), host, "description")
                                }))
                        },
                    )),
            )
            .child(when(
                move || props.end_content.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .child(when(
                            move || props.align.get() == ListItemAlign::FirstLine,
                            || {
                                text("\u{200b}")
                                    .w(px(0.))
                                    .text_size(px(14.))
                                    .accessibility_elements_hidden(true)
                            },
                        ))
                        .child(NodeContent::place(props.end_content, host, "end", |slot| {
                            slot.flex_shrink_0()
                        }))
                },
            ));
        if has_swipe.get() {
            super::list_swipe::wrap_swipe(
                row,
                props.swipe,
                props.swipe_actions,
                props.swipe_behavior,
                props.item_key,
                disabled,
                move || href.get().is_some(),
                host,
            )
            .into_element()
        } else {
            row.into_element()
        }
    })
}

impl ListElement {
    /// Append native content without replacing earlier children.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
    }
}

fn render_label(content: NodeContent, host: nsh_core::NodeId, key: &str) -> AnyElement {
    match content {
        NodeContent::Text(value) => {
            let (size, leading) = if key == "label" { (14., 20.) } else { (12., 20.) };
            super::text::text()
                .content(value)
                .max_lines(1_u32)
                .text_type(super::text::TextType::Inherit)
                .style_with(move |s| {
                    s.text_size(px(size))
                        .line_height(LineHeight::Points(px(leading)))
                })
                .into_element()
        }
        other => other.render(host, key),
    }
}

impl ListItemElement {
    /// Original Rust builder for argument-free activation callbacks.
    pub fn on_click<M>(
        self,
        handler: impl nsh_core::element::IntoProp<Option<CallbackProp>, M>,
    ) -> Self {
        self.click_handler(handler.into_prop().map(|handler| {
            handler.map(|handler| {
                ButtonClickHandler::new(move |_| {
                    let pending = handler.call(());
                    spawn(async move {
                        if let Err(error) = pending.await {
                            eprintln!("ListItem onClick: {error}");
                        }
                    });
                })
            })
        }))
    }

    /// Receives the same cancellable press snapshot as the TSX onClick handler.
    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}
