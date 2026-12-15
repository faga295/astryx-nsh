use super::{
    chat::{slot, visible},
    field::local,
};
use crate::{CodeBlockLength, NodeContent, theme};
use nsh_core::{
    AccessibilityState, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    geometry::Axis,
    prelude::*,
};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum MetadataColumns {
    #[default]
    Single,
    Multi,
    Count(u16),
}
impl JsValue for MetadataColumns {
    fn ts_type(_: &mut TsTypes) -> String {
        "'single' | 'multi' | number".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("single") => Ok(Self::Single),
            Some("multi") => Ok(Self::Multi),
            _ => u16::from_js(v).map(Self::Count),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Single => "single".to_owned().to_js(h),
            Self::Multi => "multi".to_owned().to_js(h),
            Self::Count(n) => n.to_js(h),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, PropEnum)]
pub enum MetadataLabelPosition {
    Start,
    Top,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MetadataLabel {
    pub position: Option<MetadataLabelPosition>,
    pub width: Option<CodeBlockLength>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetadataListProps {
    pub children: Prop<NodeContent>,
    #[prop(default)]
    pub columns: Prop<MetadataColumns>,
    pub label: Prop<Option<MetadataLabel>>,
    pub max_num_of_items: Prop<Option<u32>>,
    #[prop(default=Axis::Vertical)]
    pub orientation: Prop<Axis>,
    pub title: Prop<Option<NodeContent>>,
    pub accessibility_label: Prop<Option<SharedString>>,
}
#[derive(Clone, Copy)]
struct Labels {
    top: Memo<bool>,
    width: Prop<Option<MetadataLabel>>,
    max_label_width: Signal<f32>,
}

fn append_items(node: NodeContent, items: &mut Vec<NodeContent>) {
    match node {
        NodeContent::List(list) => list.into_iter().for_each(|n| append_items(n, items)),
        node if visible(&node) => items.push(node),
        _ => {}
    }
}
/// A collection of named values, with optional columns and progressive disclosure.
#[component]
pub fn MetadataList(props: MetadataListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let horizontal = move || props.orientation.get() == Axis::Horizontal;
    let top = computed(move || {
        horizontal()
            || props.label.get().and_then(|l| l.position).map_or_else(
                || {
                    !matches!(
                        props.columns.get(),
                        MetadataColumns::Single | MetadataColumns::Count(0 | 1)
                    )
                },
                |p| p == MetadataLabelPosition::Top,
            )
    });
    let max_label_width = signal(0.0_f32);
    provide_context(Labels {
        top,
        width: props.label,
        max_label_width,
    });
    let all = computed(move || {
        let mut items = vec![];
        append_items(props.children.get(), &mut items);
        items
    });
    let expanded = signal(false);
    let limit = move || {
        if horizontal() {
            None
        } else {
            props.max_num_of_items.get().map(|n| n as usize)
        }
    };
    let over = move || limit().is_some_and(|max| all.get().len() > max);
    let content = element_ref();
    view()
        .flex_col()
        .w_full()
        .text_color(theme::foreground)
        .child(when(
            move || props.title.get().as_ref().is_some_and(visible),
            move || {
                view()
                    .mb(px(12.))
                    .child(slot(props.title, cx.__host(), "title"))
            },
        ))
        .child(dynamic(move || {
            let items = all.get();
            let count = if expanded.get() {
                items.len()
            } else {
                limit().unwrap_or(items.len())
            };
            view()
                .element_ref(&content)
                .w_full()
                .test_id("astryx-tag:dl")
                .role(AccessibilityRole::List)
                .optional_label(props.accessibility_label)
                .style_with(move |s| {
                    if horizontal() {
                        s.flex_row().flex_wrap().gap(px(16.))
                    } else if top.get() {
                        let template = match props.columns.get() {
                            MetadataColumns::Single | MetadataColumns::Count(0 | 1) => {
                                "1fr".to_owned()
                            }
                            MetadataColumns::Multi => {
                                "repeat(auto-fill, minmax(280px, 1fr))".to_owned()
                            }
                            MetadataColumns::Count(n) => format!("repeat({}, 1fr)", n.max(1)),
                        };
                        s.grid()
                            .grid_template_columns(template)
                            .gap(px(if matches!(props.columns.get(), MetadataColumns::Single | MetadataColumns::Count(0 | 1)) {
                                12.
                            } else {
                                16.
                            }))
                    } else {
                        let columns = props.columns.get();
                        let single = matches!(columns, MetadataColumns::Single | MetadataColumns::Count(0 | 1));
                        let template = match columns {
                            MetadataColumns::Single | MetadataColumns::Count(0 | 1) => "1fr".to_owned(),
                            MetadataColumns::Multi => {
                                "repeat(auto-fill, minmax(280px, 1fr))".to_owned()
                            }
                            MetadataColumns::Count(n) => format!("repeat({}, 1fr)", n.max(1)),
                        };
                        let s = s.grid().grid_template_columns(template);
                        if single {
                            s.gap_y(px(8.)).gap_x(px(16.))
                        } else {
                            s.gap(px(16.))
                        }
                    }
                })
                .children(
                    items
                        .into_iter()
                        .take(count)
                        .enumerate()
                        .map(|(i, n)| n.render(cx.__host(), format!("item-{i}"))),
                )
        }))
        .child(when(over, move || {
            view()
                .self_start()
                .focusable(true)
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(move || {
                    if expanded.get() {
                        local("Show less", "收起")
                    } else {
                        local("Show more", "显示更多")
                    }
                })
                .accessibility_controls(Some(content))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(expanded.get()),
                    ..Default::default()
                })
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .py(px(8.))
                .on_press(move || expanded.set(!expanded.get_untracked()))
                .child(
                    text(move || {
                        if expanded.get() {
                            local("Show less", "收起")
                        } else {
                            local("Show more", "显示更多")
                        }
                    })
                    .text_size(px(14.))
                    .line_height(LineHeight::Points(px(20.)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::text_accent()),
                )
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetadataListItemProps {
    pub label: Prop<SharedString>,
    pub children: Prop<NodeContent>,
    pub icon: Prop<Option<NodeContent>>,
}
/// A label and its associated value within a MetadataList.
#[component]
pub fn MetadataListItem(props: MetadataListItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let config = use_context::<Labels>();
    let stacked = move || config.is_some_and(|c| c.top.get());
    let explicit_width = move || {
        config
            .and_then(|c| c.width.get())
            .and_then(|l| l.width)
            .and_then(|v| v.length())
    };
    let label_ref = element_ref();
    let label = view()
        .element_ref(&label_ref)
        .test_id("astryx-tag:dt")
        .when_some(config, move |v, cfg| {
            v.on_layout(move |bounds: &Bounds<Points>| {
                if cfg.top.get() {
                    return;
                }
                let width = bounds.size.width.0;
                if width > 0. && width > cfg.max_label_width.get_untracked() + 0.5 {
                    cfg.max_label_width.set(width);
                }
            })
        })
        .flex_row()
        .gap(px(8.))
        .items_center()
        .flex_shrink_0()
        .text_color(theme::secondary_foreground)
        .style_with(move |s| {
            if stacked() {
                s
            } else {
                let s = s.min_h(px(24.));
                if let Some(length) = explicit_width() {
                    s.w(length)
                } else {
                    let max = config.map_or(0., |c| c.max_label_width.get());
                    if max > 0. {
                        s.w(px(max))
                    } else {
                        s
                    }
                }
            }
        })
        .child(slot(props.icon, cx.__host(), "icon"))
        .child(
            text(props.label)
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::secondary_foreground),
        );
    let value = dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    });
    view()
        .min_w(px(0.))
        .text_color(theme::foreground)
        .style_with(move |s| {
            if stacked() {
                s.flex_col().gap(px(2.))
            } else {
                s.flex_row().items_start().gap(px(16.)).min_h(px(24.))
            }
        })
        .child(label)
        .child(
            view()
                .test_id("astryx-tag:dd")
                .style_with(move |s| {
                    if stacked() {
                        s
                    } else {
                        s.flex_1().min_w(px(0.)).min_h(px(24.))
                    }
                })
                .child(value),
        )
}
