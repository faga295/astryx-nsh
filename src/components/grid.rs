use super::card::container_size;
use crate::{CodeBlockLength, SpacingStep, StackCrossAlignment};
use nsh_core::{
    StyleKey, StyleValue,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, Style, TsTypes},
    prelude::*,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, PropEnum)]
pub enum GridRepeat {
    #[default]
    Fill,
    Fit,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ResponsiveColumns {
    pub min_width: f32,
    pub max: Option<u16>,
    pub repeat: Option<GridRepeat>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GridColumns {
    Fixed(u16),
    Responsive(ResponsiveColumns),
}
impl Default for GridColumns {
    fn default() -> Self {
        Self::Fixed(1)
    }
}
impl JsValue for GridColumns {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("number | {}", ResponsiveColumns::ts_type(t))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.as_number().is_some() {
            u16::from_js(v).map(Self::Fixed)
        } else {
            ResponsiveColumns::from_js(v).map(Self::Responsive)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Fixed(n) => n.to_js(h),
            Self::Responsive(c) => c.to_js(h),
        }
    }
}

impl GridColumns {
    fn tracks(self, width: f32, gap: f32) -> SharedString {
        match self {
            Self::Fixed(n) => format!("repeat({}, 1fr)", n.max(1)).into(),
            Self::Responsive(c) => {
                let mode = if c.repeat == Some(GridRepeat::Fit) {
                    "auto-fit"
                } else {
                    "auto-fill"
                };
                let mut min = c.min_width.max(1.);
                if width > 0. {
                    min = min.min(width);
                    if let Some(cap) = c.max.filter(|n| *n > 0) {
                        min = min.max((width - gap * f32::from(cap - 1)) / f32::from(cap));
                    }
                } else if c.max == Some(1) {
                    return "1fr".into();
                }
                format!("repeat({mode}, minmax({min}px, 1fr))").into()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridProps {
    #[prop(default)]
    pub columns: Prop<GridColumns>,
    pub width: Prop<Option<CodeBlockLength>>,
    pub height: Prop<Option<CodeBlockLength>>,
    pub max_width: Prop<Option<CodeBlockLength>>,
    pub min_height: Prop<Option<CodeBlockLength>>,
    #[prop(default)]
    pub gap: Prop<SpacingStep>,
    pub row_gap: Prop<Option<SpacingStep>>,
    pub column_gap: Prop<Option<SpacingStep>>,
    pub row_height: Prop<Option<f32>>,
    pub align: Prop<Option<StackCrossAlignment>>,
    pub justify: Prop<Option<StackCrossAlignment>>,
    pub children: Prop<Children>,
}

fn align_name(align: StackCrossAlignment) -> &'static str {
    match align {
        StackCrossAlignment::Start => "start",
        StackCrossAlignment::Center => "center",
        StackCrossAlignment::End => "end",
        StackCrossAlignment::Stretch => "stretch",
    }
}

#[component]
pub fn Grid(props: GridProps) -> impl IntoElement {
    let width = signal(0.);
    let gap = move || {
        props
            .column_gap
            .get()
            .unwrap_or_else(|| props.gap.get())
            .points()
            .0
    };
    view()
        .grid()
        .min_w(px(0.))
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .grid_template_columns(move || props.columns.get().tracks(width.get(), gap()))
        .style_with(move |s| {
            container_size(
                s,
                props.width,
                props.height,
                props.max_width,
                props.min_height,
            )
        })
        .state_inline_style(move || {
            let rows = props
                .row_gap
                .get()
                .unwrap_or_else(|| props.gap.get())
                .points()
                .0;
            let row_height = props.row_height.get().map(|n| format!("{n}px"));
            let mut style = Style::default();
            for (key, value) in [
                (StyleKey::RowGap, Some(StyleValue::Number(rows))),
                (StyleKey::ColumnGap, Some(StyleValue::Number(gap()))),
                (
                    StyleKey::GridAutoRows,
                    row_height.as_deref().map(StyleValue::Str),
                ),
                (
                    StyleKey::AlignItems,
                    props.align.get().map(|a| StyleValue::Str(align_name(a))),
                ),
                (
                    StyleKey::JustifyItems,
                    props.justify.get().map(|a| StyleValue::Str(align_name(a))),
                ),
            ] {
                if let Some(val) = value.and_then(|v| key.parse_value(v).ok()) {
                    style = style.with(key, val);
                }
            }
            style
        })
        .child(props.children)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridSpanColumns {
    Count(u16),
    Full,
}
impl JsValue for GridSpanColumns {
    fn ts_type(_: &mut TsTypes) -> String {
        "number | 'full'".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.as_string().as_deref() == Some("full") {
            Ok(Self::Full)
        } else {
            u16::from_js(v).map(Self::Count)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Full => SharedString::new_static("full").to_js(h),
            Self::Count(n) => n.to_js(h),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridSpanProps {
    pub columns: Prop<Option<GridSpanColumns>>,
    pub rows: Prop<Option<u16>>,
    pub children: Prop<Option<crate::NodeContent>>,
}

#[component]
pub fn GridSpan(props: GridSpanProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .grid()
        .grid_template_columns("minmax(0, 1fr)")
        .min_w(px(0.))
        .h(relative(1.))
        .style_with(move |mut s| {
            s = match props.columns.get() {
                Some(GridSpanColumns::Full) => s.col_span_full(),
                Some(GridSpanColumns::Count(n)) => s.col_span(n.max(1)),
                None => s,
            };
            if let Some(n) = props.rows.get() {
                s = s.row_span(n.max(1));
            }
            s
        })
        .child(super::chat::slot(props.children, cx.__host(), "children"))
}
