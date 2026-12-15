use super::{
    chat::{slot, visible},
    field::local,
    scrollable_area::{
        ContainerPadding, provide_container_padding, reset_container_padding,
        use_container_bleed_allowed, use_container_block_bleed, use_container_padding,
    },
};
use crate::{CodeBlockLength, NodeContent, ResizeController, SpacingStep, theme};
use nsh_core::{PointerEvents, element::watch_scroll, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum LayoutHeight {
    #[default]
    Fill,
    Auto,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Area {
    Header,
    Start,
    Content,
    End,
    Footer,
}
#[derive(Clone, Copy)]
struct LayoutDefaults {
    divider: Memo<bool>,
    padding: Prop<Option<SpacingStep>>,
    inherited_outer_x: Option<Memo<Points>>,
    inherited_outer_y: Option<Memo<Points>>,
    content_width: Prop<Option<CodeBlockLength>>,
    fill: Memo<bool>,
    has_header: Memo<bool>,
    has_footer: Memo<bool>,
    header_has_divider: Signal<Option<bool>>,
    footer_has_divider: Signal<Option<bool>>,
    start_handle_ref: Signal<Option<ElementRef>>,
    end_handle_ref: Signal<Option<ElementRef>>,
}

impl LayoutDefaults {
    fn base_x(&self) -> Points {
        self.padding
            .get()
            .map(SpacingStep::points)
            .or_else(|| self.inherited_outer_x.map(|m| m.get()))
            .unwrap_or_else(|| SpacingStep::from(4.).points())
    }

    fn base_y(&self) -> Points {
        self.padding
            .get()
            .map(SpacingStep::points)
            .or_else(|| self.inherited_outer_y.map(|m| m.get()))
            .unwrap_or_else(|| SpacingStep::from(4.).points())
    }
}

/// Registers an adjacent `ResizeHandle`'s focusable node so a collapsing
/// `LayoutPanel` in the same `Layout` slot can hand focus to its handle.
pub(super) fn register_layout_resize_handle(handle: ElementRef) {
    let Some(defaults) = use_context::<LayoutDefaults>() else {
        return;
    };
    let Some(area) = use_context::<Area>() else {
        return;
    };
    let slot_signal = match area {
        Area::Start => defaults.start_handle_ref,
        Area::End => defaults.end_handle_ref,
        _ => return,
    };
    untracked(|| {
        let _ = slot_signal.try_set(Some(handle));
    });
    cleanup(move || {
        let _ = slot_signal.try_set(None);
    });
}

/// Returns the default layout padding when a component is placed directly in a
/// `Layout` slot (such as `DialogHeader` inside `Layout.header`) without an
/// enclosing padded `LayoutHeader`/`LayoutContent` region.
pub(super) fn direct_layout_padding() -> Option<Memo<Points>> {
    let parent = use_context::<LayoutDefaults>()?;
    if use_container_padding().is_some() {
        return None;
    }
    Some(computed(move || parent.base_x()))
}

#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct LayoutProps {
    pub content: Prop<Option<NodeContent>>,
    pub children: Prop<Option<NodeContent>>,
    pub content_width: Prop<Option<CodeBlockLength>>,
    pub header: Prop<Option<NodeContent>>,
    pub footer: Prop<Option<NodeContent>>,
    pub start: Prop<Option<NodeContent>>,
    pub end: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub height: Prop<LayoutHeight>,
    pub padding: Prop<Option<SpacingStep>>,
    pub default_has_dividers: Prop<Option<bool>>,
}

/// Arrange header and footer around a center column and logical start and end panels.
#[component]
pub fn Layout(props: LayoutProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let outer = use_context::<LayoutDefaults>();
    let container_padding = use_container_padding();
    let allow_bleed = use_container_bleed_allowed();
    let layout_ref = element_ref();
    let bleed = use_container_block_bleed(container_padding, layout_ref, || true);
    let inherited_outer_x = container_padding.map(|p| p.inline_start);
    let inherited_outer_y = container_padding.map(|p| p.block_start);
    reset_container_padding();
    super::list::provide_list_padding(|| px(0.), || px(0.));
    let divider = computed(move || {
        props
            .default_has_dividers
            .get()
            .unwrap_or_else(|| outer.is_some_and(|parent| parent.divider.get()))
    });
    let fill_memo = computed(move || props.height.get() == LayoutHeight::Fill);
    let has_header = computed(move || props.header.get().as_ref().is_some_and(visible));
    let has_footer = computed(move || props.footer.get().as_ref().is_some_and(visible));
    let header_has_divider = signal(None::<bool>);
    let footer_has_divider = signal(None::<bool>);
    let start_handle_ref = signal(None::<ElementRef>);
    let end_handle_ref = signal(None::<ElementRef>);
    provide_context(LayoutDefaults {
        divider,
        padding: props.padding,
        inherited_outer_x,
        inherited_outer_y,
        content_width: props.content_width,
        fill: fill_memo,
        has_header,
        has_footer,
        header_has_divider,
        footer_has_divider,
        start_handle_ref,
        end_handle_ref,
    });
    let fill = move || fill_memo.get();
    let area = move |area: Area, node: Prop<Option<NodeContent>>, key: &'static str| {
        when(
            move || node.get().as_ref().is_some_and(visible),
            move || {
                provide_context(area);
                dynamic(move || node.get().map(|n| n.render(cx.__host(), key)))
            },
        )
    };
    let body = Prop::bind(move || props.content.get().or_else(|| props.children.get()));
    view()
        .element_ref(&layout_ref)
        .on_layout(move |_: &Bounds<Points>| bleed.note_layout())
        .min_w(px(0.))
        .min_h(px(0.))
        .ms(move || {
            container_padding
                .filter(|_| allow_bleed.get())
                .map_or(px(0.), |p| -p.inline_start.get())
        })
        .me(move || {
            container_padding
                .filter(|_| allow_bleed.get())
                .map_or(px(0.), |p| -p.inline_end.get())
        })
        .style_when(fill, |s| s.flex_1().h(relative(1.)))
        .child(area(Area::Header, props.header, "header"))
        .child(
            view()
                .flex_row()
                .min_h(px(0.))
                .min_w(px(0.))
                .style_when(fill, |s| s.flex_1())
                .child(when(
                    move || props.start.get().as_ref().is_some_and(visible),
                    move || {
                        provide_context(Area::Start);
                        // Keep start-slot ResizeHandle hit zones above the following content area
                        // (nsh-platform-web scopes z_index to immediate parent siblings, so a
                        // ResizeHandle inside a ScriptSlot host cannot stack above LayoutContent
                        // unless the start slot itself layers above content).
                        view()
                            .flex_row()
                            .min_h(px(0.))
                            .flex_shrink_0()
                            .self_stretch()
                            .z_index(1)
                            .child(dynamic(move || {
                                props.start.get().map(|n| n.render(cx.__host(), "start"))
                            }))
                    },
                ))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .items_center()
                        .child(
                            view()
                                .min_w(px(0.))
                                .min_h(px(0.))
                                .w(relative(1.))
                                .style_when(fill, |s| s.flex_1())
                                .style_with(move |s| {
                                    match props.content_width.get().and_then(|v| v.length()) {
                                        Some(w) => s.max_w(w),
                                        None => s,
                                    }
                                })
                                .child(area(Area::Content, body, "content")),
                        ),
                )
                .child(area(Area::End, props.end, "end")),
        )
        .child(area(Area::Footer, props.footer, "footer"))
}

#[derive(Clone, Copy)]
struct RegionPadding {
    padding: ContainerPadding,
    host_ref: ElementRef,
    layout_tick: Signal<u64>,
    scroll_content_height: Signal<f32>,
}

#[allow(clippy::too_many_arguments)]
fn region_padding_edges(
    inline_start: Memo<Points>,
    inline_end: Memo<Points>,
    block_start: Memo<Points>,
    block_end: Memo<Points>,
    children: Prop<Option<NodeContent>>,
    border_start: Memo<Points>,
    border_end: Memo<Points>,
) -> RegionPadding {
    let host_ref = element_ref();
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let padding = ContainerPadding::new(
        inline_start,
        inline_end,
        block_start,
        block_end,
        border_start,
        border_end,
        children,
        host_ref,
        layout_tick,
        scroll_content_height,
    );
    super::list::provide_list_padding(move || inline_start.get(), move || inline_end.get());
    provide_container_padding(padding);
    RegionPadding {
        padding,
        host_ref,
        layout_tick,
        scroll_content_height,
    }
}

fn region_padding(
    own: Prop<Option<SpacingStep>>,
    children: Prop<Option<NodeContent>>,
    block_end_override: Option<Prop<Option<SpacingStep>>>,
    border_start: Memo<Points>,
    border_end: Memo<Points>,
) -> RegionPadding {
    let parent = use_context::<LayoutDefaults>();
    let pad_x = computed(move || {
        own.get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_x())
            })
    });
    let pad_y = computed(move || {
        own.get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_y())
            })
    });
    let block_end = computed(move || {
        block_end_override
            .and_then(|p| p.get())
            .map_or_else(|| pad_y.get(), SpacingStep::points)
    });
    region_padding_edges(pad_x, pad_x, pad_y, block_end, children, border_start, border_end)
}

macro_rules! layout_band {
    ($name:ident,$props:ident,$header:expr,$($extra:tt)*)=>{
        #[derive(Clone,Copy,Debug,PartialEq,Props)]
        pub struct $props {
            pub children:Prop<Option<NodeContent>>, pub height:Prop<Option<CodeBlockLength>>,
            pub padding:Prop<Option<SpacingStep>>,pub has_divider:Prop<Option<bool>>,
            pub label:Prop<Option<SharedString>>,pub role:Prop<Option<AccessibilityRole>>,
            $($extra)*
        }
        #[component]
        pub fn $name(props:$props,cx:Scope<NoEvent>)->impl IntoElement{
            let parent=use_context::<LayoutDefaults>();
            let has_divider=computed(move ||props.has_divider.get().unwrap_or_else(||parent.is_some_and(|p|p.divider.get())));
            if let Some(parent)=parent {
                let divider_slot = if $header { parent.header_has_divider } else { parent.footer_has_divider };
                effect(move || {
                    let _ = divider_slot.try_set(Some(has_divider.get()));
                });
                cleanup(move || {
                    let _ = divider_slot.try_set(None);
                });
            }
            let border_start=computed(move || if !$header && has_divider.get() { px(1.) } else { px(0.) });
            let border_end=computed(move || if $header && has_divider.get() { px(1.) } else { px(0.) });
            let rp=region_padding(props.padding,props.children,props.block_end(),border_start,border_end);
            let padding=rp.padding;
            let content_width = move || parent.and_then(|p| p.content_width.get().and_then(|v| v.length()));
            let inner = view()
                .element_ref(&rp.host_ref)
                .on_layout(move |_: &Bounds<Points>| rp.layout_tick.update(|n| *n += 1))
                .min_w(px(0.))
                .w(relative(1.))
                .ps(move || padding.inline_start.get())
                .pe(move || padding.inline_end.get())
                .pt(move || padding.effective_block_start.get())
                .pb(move || padding.effective_block_end.get())
                .style_with(move |s| match content_width() {
                    Some(w) => s.max_w(w),
                    None => s,
                })
                .child(slot(props.children,cx.__host(),"children"));
            view()
                .min_w(px(0.)).flex_shrink_0().items_center().optional_label(props.label)
                .role(move ||props.role.get().unwrap_or_default())
                .style_with(move |s| {
                    let s=if let Some(h)=props.height.get().and_then(|v|v.length()){s.h(h)}else{s};
                    if !has_divider.get(){s}else if $header{s.border_b_1().border_color(theme::border)}else{s.border_t_1().border_color(theme::border)}
                })
                .child(inner)
        }
    };
}
layout_band!(LayoutHeader,LayoutHeaderProps,true,pub padding_block_end:Prop<Option<SpacingStep>>,);
layout_band!(LayoutFooter, LayoutFooterProps, false,);
impl LayoutHeaderProps {
    fn block_end(&self) -> Option<Prop<Option<SpacingStep>>> {
        Some(self.padding_block_end)
    }
}
impl LayoutFooterProps {
    fn block_end(&self) -> Option<Prop<Option<SpacingStep>>> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct LayoutContentProps {
    pub children: Prop<Option<NodeContent>>,
    pub padding: Prop<Option<SpacingStep>>,
    #[prop(default = true)]
    pub is_scrollable: Prop<bool>,
    pub role: Prop<Option<AccessibilityRole>>,
    pub label: Prop<Option<SharedString>>,
}
#[allow(clippy::too_many_arguments)]
fn region(
    children: Prop<Option<NodeContent>>,
    scrollable: Prop<bool>,
    label: Prop<Option<SharedString>>,
    role: Prop<Option<AccessibilityRole>>,
    rp: RegionPadding,
    fill: impl Fn() -> bool + Copy + 'static,
    concealed: impl Fn() -> bool + Copy + 'static,
    host: nsh_core::NodeId,
) -> AnyElement {
    let scroll_ref = element_ref();
    let viewport_height = signal(px(0.));
    let focused = signal(false);
    effect(move || {
        if !scrollable.get() || concealed() {
            rp.scroll_content_height.set(0.);
        }
    });
    watch_scroll(
        move || (scrollable.get() && !concealed()).then(|| scroll_ref.node()).flatten(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next_content = event.content_size.height.0;
            let content_changed =
                (rp.scroll_content_height.get_untracked() - next_content).abs() > 0.5;
            if content_changed {
                rp.scroll_content_height.set(next_content);
            }
            let next_viewport = event.size.height;
            let viewport_changed =
                (viewport_height.get_untracked().0 - next_viewport.0).abs() > 0.5;
            if viewport_changed {
                viewport_height.set(next_viewport);
            }
            if content_changed || viewport_changed {
                rp.layout_tick.update(|n| *n += 1);
            }
        },
    );
    let overflows = move || {
        !concealed() && {
            let viewport = viewport_height.get();
            viewport > px(0.) && rp.scroll_content_height.get() > viewport.0 + 1.
        }
    };
    dynamic(move || {
        let is_scrollable = scrollable.get();
        let resolved_role = move || {
            role.get().unwrap_or_else(|| {
                if label.get().is_some() {
                    AccessibilityRole::Region
                } else if is_scrollable && overflows() {
                    AccessibilityRole::Group
                } else {
                    AccessibilityRole::None
                }
            })
        };
        let resolved_label = move || {
            label.get().or_else(|| {
                (is_scrollable && overflows()).then(|| SharedString::new_static(local("Content", "内容")))
            })
        };
        if is_scrollable {
            scroll()
                .element_ref(&scroll_ref)
                .min_w(px(0.))
                .min_h(px(0.))
                .style_when(fill, |s| s.flex_auto())
                .focusable(move || !concealed() && (focused.get() || overflows()))
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .focus_visible(|s| {
                    s.outline(px(2.))
                        .outline_offset(px(-2.))
                        .outline_color(theme::focus)
                })
                .on_layout(move |bounds: &Bounds<Points>| {
                    viewport_height.set(bounds.size.height);
                    rp.layout_tick.update(|n| *n += 1);
                })
                .optional_label(resolved_label)
                .role(resolved_role)
                .child(
                    view()
                        .element_ref(&rp.host_ref)
                        .on_layout(move |_: &Bounds<Points>| rp.layout_tick.update(|n| *n += 1))
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .flex_shrink_0()
                        .style_when(fill, |s| s.h(relative(1.)))
                        .ps(move || rp.padding.inline_start.get())
                        .pe(move || rp.padding.inline_end.get())
                        .pt(move || rp.padding.effective_block_start.get())
                        .pb(move || rp.padding.effective_block_end.get())
                        .child(slot(children, host, "children")),
                )
                .into_element()
        } else {
            view()
                .element_ref(&rp.host_ref)
                .on_layout(move |_: &Bounds<Points>| rp.layout_tick.update(|n| *n += 1))
                .min_w(px(0.))
                .min_h(px(0.))
                .style_when(fill, |s| s.flex_auto().h(relative(1.)))
                .ps(move || rp.padding.inline_start.get())
                .pe(move || rp.padding.inline_end.get())
                .pt(move || rp.padding.effective_block_start.get())
                .pb(move || rp.padding.effective_block_end.get())
                .optional_label(label)
                .role(resolved_role)
                .child(slot(children, host, "children"))
                .into_element()
        }
    })
}
/// The scrollable or in-flow center of a Layout.
#[component]
pub fn LayoutContent(props: LayoutContentProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let parent = use_context::<LayoutDefaults>();
    let fill = move || parent.is_none_or(|p| p.fill.get());
    let zero = computed(|| px(0.));
    let inline = computed(move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_x())
            })
    });
    let block_start = computed(move || {
        if let Some(own) = props.padding.get() {
            return own.points();
        }
        if let Some(parent) = parent {
            if parent.has_header.get() && parent.header_has_divider.get() == Some(false) {
                return px(0.);
            }
            return parent.base_y();
        }
        SpacingStep::from(4.).points()
    });
    let block_end = computed(move || {
        if let Some(own) = props.padding.get() {
            return own.points();
        }
        if let Some(parent) = parent {
            if parent.has_footer.get() && parent.footer_has_divider.get() == Some(false) {
                return px(0.);
            }
            return parent.base_y();
        }
        SpacingStep::from(4.).points()
    });
    let rp = region_padding_edges(
        inline,
        inline,
        block_start,
        block_end,
        props.children,
        zero,
        zero,
    );
    view()
        .min_w(px(0.))
        .min_h(px(0.))
        .style_when(fill, |s| s.flex_auto().h(relative(1.)))
        .child(region(
            props.children,
            props.is_scrollable,
            props.label,
            props.role,
            rp,
            fill,
            || false,
            cx.__host(),
        ))
}
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct LayoutPanelProps {
    pub children: Prop<Option<NodeContent>>,
    pub padding: Prop<Option<SpacingStep>>,
    #[prop(default)]
    pub has_divider: Prop<bool>,
    #[prop(default = true)]
    pub is_scrollable: Prop<bool>,
    pub role: Prop<Option<AccessibilityRole>>,
    pub label: Prop<Option<SharedString>>,
    pub width: Prop<Option<CodeBlockLength>>,
    pub resizable: Prop<Option<ResizeController>>,
}
/// A logical side panel whose width can follow a ResizeHandle controller.
#[component]
pub fn LayoutPanel(props: LayoutPanelProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let area = use_context::<Area>();
    let parent = use_context::<LayoutDefaults>();
    let fill = move || parent.is_none_or(|p| p.fill.get());
    let zero = computed(|| px(0.));
    let width = move || {
        props
            .resizable
            .get()
            .map(|r| px(r.props().size).into())
            .or_else(|| props.width.get().and_then(|v| v.length()))
    };
    let is_zero_width = computed(move || {
        if let Some(r) = props.resizable.get() {
            let p = r.props();
            return p.is_collapsed || p.size <= 0.;
        }
        matches!(
            props.width.get().and_then(|v| v.length()),
            Some(DefiniteLength::Absolute(nsh_core::geometry::AbsoluteLength::Points(pts))) if pts.0 <= 0.
        )
    });
    let was_collapsed = stored(is_zero_width.get_untracked());
    effect(move || {
        let collapsed = is_zero_width.get();
        let prev = was_collapsed.replace(collapsed);
        if collapsed
            && !prev
            && let Some(parent) = parent
        {
            let handle = match area {
                Some(Area::Start) => parent.start_handle_ref.get_untracked(),
                Some(Area::End) => parent.end_handle_ref.get_untracked(),
                _ => None,
            };
            if let Some(handle) = handle {
                handle.focus();
            }
        }
    });
    let inline_start = computed(move || {
        if is_zero_width.get() {
            return px(0.);
        }
        if let Some(own) = props.padding.get() {
            return own.points();
        }
        if area == Some(Area::End) && !props.has_divider.get() {
            return px(0.);
        }
        parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_x())
    });
    let inline_end = computed(move || {
        if is_zero_width.get() {
            return px(0.);
        }
        if let Some(own) = props.padding.get() {
            return own.points();
        }
        if area == Some(Area::Start) && !props.has_divider.get() {
            return px(0.);
        }
        parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_x())
    });
    let block = computed(move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                parent.map_or_else(|| SpacingStep::from(4.).points(), |p| p.base_y())
            })
    });
    let rp = region_padding_edges(
        inline_start,
        inline_end,
        block,
        block,
        props.children,
        zero,
        zero,
    );
    view()
        .min_h(px(0.))
        .style_when(fill, |s| s.h(relative(1.)))
        .flex_shrink_0()
        .overflow_hidden()
        .pointer_events(move || {
            if is_zero_width.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .accessibility_elements_hidden(move || is_zero_width.get())
        .style_with(move |s| {
            let s = match width() {
                Some(w) => s.w(w),
                None => s,
            };
            if props.has_divider.get() && !is_zero_width.get() {
                match area {
                    Some(Area::Start) => s.border_e(px(1.)).border_color(theme::border),
                    Some(Area::End) => s.border_s(px(1.)).border_color(theme::border),
                    _ => s,
                }
            } else {
                s
            }
        })
        .child(when(move || !is_zero_width.get(), move || {
            region(
                props.children,
                props.is_scrollable,
                props.label,
                props.role,
                rp,
                fill,
                move || is_zero_width.get(),
                cx.__host(),
            )
        }))
}
