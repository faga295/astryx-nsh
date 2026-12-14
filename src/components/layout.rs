use super::{
    chat::{slot, visible},
    scrollable_area::{
        ContainerPadding, provide_container_padding, reset_container_padding,
        use_container_bleed_allowed, use_container_block_bleed, use_container_padding,
    },
};
use crate::{CodeBlockLength, NodeContent, ResizeController, SpacingStep, theme};
use nsh_core::{element::watch_scroll, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum LayoutHeight {
    #[default]
    Fill,
    Auto,
}
#[derive(Clone, Copy)]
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
    fill: Memo<bool>,
}

/// Returns the default layout padding when a component is placed directly in a
/// `Layout` slot (such as `DialogHeader` inside `Layout.header`) without an
/// enclosing padded `LayoutHeader`/`LayoutContent` region.
pub(super) fn direct_layout_padding() -> Option<Memo<Points>> {
    let parent = use_context::<LayoutDefaults>()?;
    if use_container_padding().is_some() {
        return None;
    }
    Some(computed(move || {
        parent
            .padding
            .get()
            .unwrap_or(SpacingStep::from(4.))
            .points()
    }))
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
    reset_container_padding();
    super::list::provide_list_padding(|| px(0.), || px(0.));
    let divider = computed(move || {
        props
            .default_has_dividers
            .get()
            .unwrap_or_else(|| outer.is_some_and(|parent| parent.divider.get()))
    });
    let fill_memo = computed(move || props.height.get() == LayoutHeight::Fill);
    provide_context(LayoutDefaults {
        divider,
        padding: props.padding,
        fill: fill_memo,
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
                .child(area(Area::Start, props.start, "start"))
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

struct RegionPadding {
    padding: ContainerPadding,
    host_ref: ElementRef,
    layout_tick: Signal<u64>,
    scroll_content_height: Signal<f32>,
}

fn region_padding(
    own: Prop<Option<SpacingStep>>,
    children: Prop<Option<NodeContent>>,
    block_end_override: Option<Prop<Option<SpacingStep>>>,
    border_start: Memo<Points>,
    border_end: Memo<Points>,
) -> RegionPadding {
    let parent = use_context::<LayoutDefaults>();
    let pad = computed(move || {
        own.get()
            .or_else(|| parent.and_then(|p| p.padding.get()))
            .unwrap_or(SpacingStep::from(4.))
            .points()
    });
    let block_end = computed(move || {
        block_end_override
            .and_then(|p| p.get())
            .map_or_else(|| pad.get(), SpacingStep::points)
    });
    let host_ref = element_ref();
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let padding = ContainerPadding::new(
        pad,
        pad,
        pad,
        block_end,
        border_start,
        border_end,
        children,
        host_ref,
        layout_tick,
        scroll_content_height,
    );
    super::list::provide_list_padding(move || pad.get(), move || pad.get());
    provide_container_padding(padding);
    RegionPadding {
        padding,
        host_ref,
        layout_tick,
        scroll_content_height,
    }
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
            let border_start=computed(move || if !$header && has_divider.get() { px(1.) } else { px(0.) });
            let border_end=computed(move || if $header && has_divider.get() { px(1.) } else { px(0.) });
            let rp=region_padding(props.padding,props.children,props.block_end(),border_start,border_end);
            let padding=rp.padding;
            let root=view()
                .element_ref(&rp.host_ref)
                .on_layout(move |_: &Bounds<Points>| rp.layout_tick.update(|n| *n += 1))
                .min_w(px(0.)).flex_shrink_0().optional_label(props.label)
                .role(move ||props.role.get().unwrap_or_default())
                .ps(move || padding.inline_start.get())
                .pe(move || padding.inline_end.get())
                .pt(move || padding.effective_block_start.get())
                .pb(move || padding.effective_block_end.get())
                .style_with(move |s| {
                    let s=if let Some(h)=props.height.get().and_then(|v|v.length()){s.h(h)}else{s};
                    if !has_divider.get(){s}else if $header{s.border_b_1().border_color(theme::border)}else{s.border_t_1().border_color(theme::border)}
                });
            root.child(slot(props.children,cx.__host(),"children"))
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
fn region(
    children: Prop<Option<NodeContent>>,
    scrollable: Prop<bool>,
    label: Prop<Option<SharedString>>,
    role: Prop<Option<AccessibilityRole>>,
    rp: RegionPadding,
    fill: impl Fn() -> bool + Copy + 'static,
    host: nsh_core::NodeId,
) -> AnyElement {
    let scroll_ref = element_ref();
    effect(move || {
        if !scrollable.get() {
            rp.scroll_content_height.set(0.);
        }
    });
    watch_scroll(
        move || scrollable.get().then(|| scroll_ref.node()).flatten(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next_content = event.content_size.height.0;
            if (rp.scroll_content_height.get_untracked() - next_content).abs() > 0.5 {
                rp.scroll_content_height.set(next_content);
                rp.layout_tick.update(|n| *n += 1);
            }
        },
    );
    dynamic(move || {
        let role = move || {
            role.get().unwrap_or_else(|| {
                if label.get().is_some() {
                    AccessibilityRole::Region
                } else {
                    AccessibilityRole::None
                }
            })
        };
        if scrollable.get() {
            scroll()
                .element_ref(&scroll_ref)
                .min_w(px(0.))
                .min_h(px(0.))
                .style_when(fill, |s| s.flex_auto())
                .optional_label(label)
                .role(role)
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
                .role(role)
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
    let rp = region_padding(props.padding, props.children, None, zero, zero);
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
    let rp = region_padding(props.padding, props.children, None, zero, zero);
    let width = move || {
        props
            .resizable
            .get()
            .map(|r| px(r.props().size).into())
            .or_else(|| props.width.get().and_then(|v| v.length()))
    };
    view()
        .min_h(px(0.))
        .style_when(fill, |s| s.h(relative(1.)))
        .flex_shrink_0()
        .overflow_hidden()
        .style_with(move |s| {
            let s = match width() {
                Some(w) => s.w(w),
                None => s,
            };
            if props.has_divider.get() {
                match area {
                    Some(Area::Start) => s.border_e(px(1.)).border_color(theme::border),
                    Some(Area::End) => s.border_s(px(1.)).border_color(theme::border),
                    _ => s,
                }
            } else {
                s
            }
        })
        .child(region(
            props.children,
            props.is_scrollable,
            props.label,
            props.role,
            rp,
            fill,
            cx.__host(),
        ))
}
