use super::chat::slot;
use crate::{ButtonClickHandler, LinkComponentType, LinkDestination, NodeContent, theme};
use nsh_core::{
    element::{ImageSrc, JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum AvatarSize {
    Xsm,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Points(f32),
}
impl AvatarSize {
    pub(super) fn points(self) -> f32 {
        match self {
            Self::Xsm => 20.,
            Self::Sm => 24.,
            Self::Md => 36.,
            Self::Lg => 48.,
            Self::Xl => 128.,
            Self::Points(n) => n.max(0.),
        }
    }
}
impl JsValue for AvatarSize {
    fn ts_type(_: &mut TsTypes) -> String {
        "'xsm' | 'sm' | 'md' | 'lg' | 'xl' | number".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            return Ok(Self::Points(n as f32));
        }
        match v.as_string().as_deref() {
            Some("xsm") => Ok(Self::Xsm),
            Some("sm") => Ok(Self::Sm),
            Some("md") => Ok(Self::Md),
            Some("lg") => Ok(Self::Lg),
            Some("xl") => Ok(Self::Xl),
            _ => Err(v.expected("an avatar size")),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let s = match self {
            Self::Xsm => "xsm",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
            Self::Points(n) => return n.to_js(h),
        };
        SharedString::new_static(s).to_js(h)
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, PropEnum)]
pub enum AvatarShape {
    #[default]
    Circle,
    Rounded,
    Square,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvatarTooltip {
    Enabled(bool),
    Text(SharedString),
}
impl Default for AvatarTooltip {
    fn default() -> Self {
        Self::Enabled(true)
    }
}
impl JsValue for AvatarTooltip {
    fn ts_type(_: &mut TsTypes) -> String {
        "boolean | string".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(b) = v.as_bool() {
            Ok(Self::Enabled(b))
        } else {
            SharedString::from_js(v).map(Self::Text)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Enabled(b) => b.to_js(h),
            Self::Text(s) => s.to_js(h),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct AvatarProps {
    pub name: Prop<Option<SharedString>>,
    pub alt: Prop<Option<SharedString>>,
    pub src: Prop<Option<ImageSrc>>,
    pub fallback_src: Prop<Option<ImageSrc>>,
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    #[prop(default)]
    pub shape: Prop<AvatarShape>,
    pub status: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub tooltip: Prop<AvatarTooltip>,
    pub href: Prop<Option<SharedString>>,
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    pub target: Prop<Option<SharedString>>,
    pub rel: Prop<Option<SharedString>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
}

fn initials(name: &str) -> String {
    let mut words = name.split_whitespace().filter_map(|word| {
        word.graphemes(true).find(|g| {
            g.chars()
                .any(|c| c.is_alphanumeric() || ('\u{1f000}'..='\u{1faff}').contains(&c))
        })
    });
    let Some(first) = words.next() else {
        return String::new();
    };
    format!("{}{}", first, words.last().unwrap_or("")).to_uppercase()
}
#[derive(Clone, Copy)]
struct AvatarStatus(Signal<Option<SharedString>>);

/// A profile image, falling back to a second image, initials, then a silhouette.
#[component]
pub fn Avatar(props: AvatarProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let named = move || props.name.get().filter(|s| !s.trim().is_empty());
    let status = signal(None::<SharedString>);
    provide_context(AvatarStatus(status));
    let name = move || {
        let base = props
            .alt
            .get()
            .filter(|s| !s.trim().is_empty())
            .or_else(named);
        match (base, status.get()) {
            (Some(a), Some(b)) => Some(format!("{a}, {b}").into()),
            (a, b) => a.or(b),
        }
    };
    let tip = move || match props.tooltip.get() {
        AvatarTooltip::Enabled(false) => None,
        AvatarTooltip::Enabled(true) => named(),
        AvatarTooltip::Text(s) => Some(s),
    };
    let group = use_context::<super::avatar_group::AvatarGroupContext>();
    let group_size = group.as_ref().map(|g| g.size);
    let group_shape = group.as_ref().map(|g| g.shape);
    let group_overlap_memo = group.as_ref().map(|g| g.overlap);
    let resolved_size = move || group_size.map_or_else(|| props.size.get(), |s| s.get());
    let resolved_shape = move || group_shape.map_or_else(|| props.shape.get(), |s| s.get());
    let failed = signal(None::<ImageSrc>);
    let fallback_failed = signal(None::<ImageSrc>);
    let pixels = move || resolved_size().points();
    let in_group = group.is_some();
    let group_overlap = move || group_overlap_memo.map_or(0., |o| o.get());
    let picture = move || {
        let plate = view()
            .size(move || px(pixels()))
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(theme::neutral)
            .style_with(move |s| {
                if in_group {
                    s.border(px(2.)).border_color(theme::surface())
                } else {
                    s
                }
            })
            .rounded(move || {
                px(match resolved_shape() {
                    AvatarShape::Circle => 9999.,
                    AvatarShape::Rounded => pixels() * 0.2,
                    AvatarShape::Square => 0.,
                })
            })
            .child(dynamic(move || {
                if let Some(src) = props
                    .src
                    .get()
                    .filter(|s| !s.is_empty() && failed.get().as_ref() != Some(s))
                {
                    return image(src.clone())
                        .size(relative(1.))
                        .on_error(move |_: &str| failed.set(Some(src.clone())))
                        .into_element();
                }
                if let Some(src) = props
                    .fallback_src
                    .get()
                    .filter(|s| !s.is_empty() && fallback_failed.get().as_ref() != Some(s))
                {
                    return image(src.clone())
                        .size(relative(1.))
                        .on_error(move |_: &str| fallback_failed.set(Some(src.clone())))
                        .into_element();
                }
                let letters = initials(named().as_deref().unwrap_or_default());
                if !letters.is_empty() {
                    return text(letters)
                        .text_size(move || px(pixels() * 0.4))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::foreground)
                        .into_element();
                }
                view()
                    .items_center()
                    .gap(move || px(pixels() * 0.04))
                    .child(
                        view()
                            .size(move || px(pixels() * 0.21))
                            .rounded_full()
                            .bg(theme::secondary_foreground),
                    )
                    .child(
                        view()
                            .w(move || px(pixels() * 0.46))
                            .h(move || px(pixels() * 0.20))
                            .rounded_full()
                            .bg(theme::secondary_foreground),
                    )
                    .into_element()
            }));
        view().relative().self_start().child(plate).child(when(
            move || props.status.get().is_some(),
            move || {
                view()
                    .absolute()
                    .bottom(px(0.))
                    .style_with(|s| {
                        if nsh_core::element::layout_rtl() {
                            s.left(px(0.))
                        } else {
                            s.right(px(0.))
                        }
                    })
                    .child(slot(props.status, cx.__host(), "status"))
            },
        ))
    };
    let selected = computed(|| false);
    let interactive_disabled = computed(move || {
        props.click_handler.get().is_none()
            || props
                .href
                .get()
                .filter(|s| super::valid_destination(s))
                .is_some()
    });
    let focus_node = group
        .as_ref()
        .map(|g| g.focus.register(selected, interactive_disabled));
    let group_for_render = group.clone();
    dynamic(move || {
        if let Some(href) = props.href.get().filter(|s| super::valid_destination(s)) {
            let link_el = crate::link(NodeContent::new(picture))
                .href(Some(LinkDestination::Path(href)))
                .link_as(props.link_as)
                .target(props.target)
                .rel(props.rel)
                .click_handler(props.click_handler)
                .label(name)
                .tooltip(tip)
                .has_underline(false);
            return if in_group {
                view()
                    .ms(move || px(-group_overlap()))
                    .child(link_el)
                    .into_element()
            } else {
                link_el.into_element()
            };
        }
        let interactive = props.click_handler.get().is_some();
        let root = if interactive {
            if let (Some(g), Some(node)) = (&group_for_render, focus_node) {
                g.focus.row(node)
            } else {
                view()
                    .focusable(true)
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
            }
            .role(AccessibilityRole::Button)
            .on_press(move |p: &PressEvent| {
                super::interactive_card::activate(*p, props.click_handler.get_untracked(), None)
            })
        } else {
            view()
                .role(AccessibilityRole::Image)
                .accessibility_elements_hidden(move || name().is_none())
        };
        root.ms(move || px(-group_overlap()))
            .optional_label(name)
            .self_start()
            .tooltip(super::field::tip(move || tip().unwrap_or_default()))
            .child(picture())
            .into_element()
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarStatusDotProps {
    #[prop(default=crate::StatusDotVariant::Success)]
    pub variant: Prop<crate::StatusDotVariant>,
    pub label: Prop<Option<SharedString>>,
    pub icon: Prop<Option<NodeContent>>,
}
#[component]
pub fn AvatarStatusDot(props: AvatarStatusDotProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    if let Some(AvatarStatus(status)) = use_context() {
        effect(move || status.set(props.label.get()));
        cleanup(move || {
            status.try_set(None);
        });
    }
    crate::status_dot()
        .variant(props.variant)
        .icon(NodeContent::forward_opt(props.icon, host))
        .label(move || props.label.get().unwrap_or_default())
}
