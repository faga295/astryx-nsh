use super::{
    chat::{slot, visible},
    scrollable_area::ContainerPadding,
};
use crate::{CodeBlockLength, NodeContent, ResizeController, SpacingStep, theme};
use nsh_core::prelude::*;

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

pub(crate) fn visible_items<'a>(content: &'a NodeContent, out: &mut Vec<&'a NodeContent>) {
    match content {
        NodeContent::List(items) => {
            for item in items {
                visible_items(item, out);
            }
        }
        other if visible(other) => out.push(other),
        _ => {}
    }
}

fn render_content_area(
    content: &NodeContent,
    fill: bool,
    host: nsh_core::NodeId,
    key: &'static str,
) -> Vec<AnyElement> {
    let mut items = Vec::new();
    visible_items(content, &mut items);
    if fill && items.len() == 1 && matches!(items[0], NodeContent::Script(_)) {
        return vec![
            view()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .grid()
                .grid_cols(1)
                .grid_rows(1)
                .child(items[0].render(host, key))
                .into_element(),
        ];
    }
    if items.len() == 1 {
        return vec![items[0].render(host, key)];
    }
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| item.render(host, format!("{key}:{index}")))
        .collect()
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
    let content_area = when(
        move || body.get().as_ref().is_some_and(visible),
        move || {
            provide_context(Area::Content);
            dynamic(move || {
                body.get()
                    .map(|n| render_content_area(&n, fill(), cx.__host(), "content"))
                    .unwrap_or_default()
            })
        },
    );
    view()
        .min_w(px(0.))
        .min_h(px(0.))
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
                                .child(content_area),
                        ),
                )
                .child(area(Area::End, props.end, "end")),
        )
        .child(area(Area::Footer, props.footer, "footer"))
}

fn padding(own: Prop<Option<SpacingStep>>) -> Memo<Points> {
    let parent = use_context::<LayoutDefaults>();
    let padding = computed(move || {
        own.get()
            .or_else(|| parent.and_then(|p| p.padding.get()))
            .unwrap_or(SpacingStep::from(4.))
            .points()
    });
    super::list::provide_list_padding(move || padding.get(), move || padding.get());
    provide_context(ContainerPadding {
        inline_start: padding,
        inline_end: padding,
        block_start: padding,
        block_end: padding,
    });
    padding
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
            let padding=padding(props.padding);
            let root=view().min_w(px(0.)).flex_shrink_0().optional_label(props.label)
                .role(move ||props.role.get().unwrap_or_default()).p(move ||padding.get())
                .style_with(move |s| {
                    let s=if let Some(h)=props.height.get().and_then(|v|v.length()){s.h(h)}else{s};
                    let divider=props.has_divider.get().unwrap_or_else(||parent.is_some_and(|p|p.divider.get()));
                    if !divider{s}else if $header{s.border_b_1().border_color(theme::border)}else{s.border_t_1().border_color(theme::border)}
                });
            root.pb(move ||props.block_end().and_then(|p|p.get()).map_or_else(||padding.get(),SpacingStep::points))
                .child(slot(props.children,cx.__host(),"children"))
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
    pad: Memo<Points>,
    fill: impl Fn() -> bool + Copy + 'static,
    host: nsh_core::NodeId,
) -> AnyElement {
    dynamic(move || {
        let body = view()
            .min_w(px(0.))
            .p(move || pad.get())
            .child(slot(children, host, "children"));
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
                .min_w(px(0.))
                .min_h(px(0.))
                .style_when(fill, |s| s.flex_1())
                .optional_label(label)
                .role(role)
                .child(body)
                .into_element()
        } else {
            body.optional_label(label).role(role).into_element()
        }
    })
}
/// The scrollable or in-flow center of a Layout.
#[component]
pub fn LayoutContent(props: LayoutContentProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let parent = use_context::<LayoutDefaults>();
    let fill = move || parent.is_none_or(|p| p.fill.get());
    view()
        .min_w(px(0.))
        .min_h(px(0.))
        .style_when(fill, |s| s.flex_1().h(relative(1.)))
        .child(region(
            props.children,
            props.is_scrollable,
            props.label,
            props.role,
            padding(props.padding),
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
            padding(props.padding),
            fill,
            cx.__host(),
        ))
}
