use super::{
    chat::slot,
    i18n::{I18nContext, TextDirection},
    interaction::{self, FocusRingTone},
};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ContentRenderer, LinkComponentType, LinkDestination,
    NodeContent, theme,
};
use nsh_core::{
    LineHeight, ResizeMode,
    element::{ImageSrc, JsHost, JsIn, JsOwned, KeyOptions, PropError, TsTypes, open_url},
    open_url::check_url,
    prelude::*,
};
use std::{cell::Cell, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;

/// Offset ratio `(1 - 1/sqrt(2)) / 2` placing a status dot center on the 45° circle edge.
const CIRCLE_EDGE_OFFSET_RATIO: f32 = (1.0 - std::f32::consts::FRAC_1_SQRT_2) / 2.0;

/// Width of the surface-colored cutout ring around grouped Avatars and AvatarGroupOverflow.
pub(super) const GROUP_RING_WIDTH: f32 = 2.0;

/// Upstream person silhouette shown when an Avatar has neither an image nor initials.
const DEFAULT_PERSON_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z"/></svg>"#;

pub(super) fn avatar_radius(shape: AvatarShape) -> Points {
    match shape {
        AvatarShape::Circle => theme::radius_full(),
        AvatarShape::Rounded => theme::radius_element(),
        AvatarShape::Square => theme::radius_none(),
    }
}

pub(super) fn is_rtl() -> bool {
    use_context::<I18nContext>()
        .map(|ctx| ctx.direction.get() == TextDirection::Rtl)
        .unwrap_or_else(nsh_core::element::layout_rtl)
}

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
    /// Internal projection node supplied by `src/components/avatar.tsx` so JS custom
    /// link components wrap the Avatar's visual frame directly as `props.children`.
    #[doc(hidden)]
    #[prop(rename = "__linkContent")]
    pub link_content: Prop<Option<NodeContent>>,
}

#[derive(Clone)]
struct AvatarLinkPicture(Rc<dyn Fn() -> AnyElement>);

#[derive(Clone, Debug, PartialEq, Props)]
pub(crate) struct AvatarLinkContentProps {}

/// Internal projection of an Avatar's visual frame into custom JS link components.
#[component]
#[doc(hidden)]
pub(crate) fn AvatarLinkContent(
    _props: AvatarLinkContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let picture = use_context::<AvatarLinkPicture>();
    dynamic(move || picture.as_ref().map(|p| (p.0)()))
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
#[derive(Clone)]
struct AvatarStatus {
    label: Signal<Option<SharedString>>,
    owner: Rc<Cell<u64>>,
    next_owner: Rc<Cell<u64>>,
}

impl AvatarStatus {
    fn new() -> Self {
        Self {
            label: signal(None::<SharedString>),
            owner: Rc::new(Cell::new(0)),
            next_owner: Rc::new(Cell::new(0)),
        }
    }

    fn claim(&self) -> u64 {
        let id = self.next_owner.get().wrapping_add(1).max(1);
        self.next_owner.set(id);
        self.owner.set(id);
        id
    }

    fn release(&self, id: u64) {
        if self.owner.get() == id {
            self.owner.set(0);
            self.label.try_set(None);
        }
    }
}

/// Reactive numeric avatar size (in points) consumed by descendant [`AvatarStatusDot`]s.
#[derive(Clone, Copy)]
struct AvatarSizeCtx(Memo<f32>);

/// Discrete 3-tier status dot metrics matching upstream `AvatarStatusDot.tsx`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StatusDotMetrics {
    dot_size: f32,
    border_width: f32,
    icon_size: f32,
    glyph_stroke: f32,
}

impl StatusDotMetrics {
    fn for_avatar_size(avatar_size: f32) -> Self {
        if avatar_size <= 36.0 {
            Self {
                dot_size: 10.0,
                border_width: 1.0,
                icon_size: 0.0,
                glyph_stroke: 1.0,
            }
        } else if avatar_size <= 72.0 {
            Self {
                dot_size: 20.0,
                border_width: 2.0,
                icon_size: 12.0,
                glyph_stroke: 1.5,
            }
        } else {
            Self {
                dot_size: 32.0,
                border_width: 4.0,
                icon_size: 18.0,
                glyph_stroke: 2.0,
            }
        }
    }

    fn inner_field(self) -> f32 {
        self.dot_size - self.border_width * 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusDotGlyphShape {
    Ring,
    Minus,
}

fn status_dot_glyph_svg(shape: StatusDotGlyphShape, field: f32, stroke: f32) -> String {
    let center = field / 2.0;
    match shape {
        StatusDotGlyphShape::Ring => {
            let r = (field - stroke) / 2.0;
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {field} {field}" width="{field}" height="{field}" fill="none"><circle cx="{center}" cy="{center}" r="{r}" fill="none" stroke="currentColor" stroke-width="{stroke}"/></svg>"#
            )
        }
        StatusDotGlyphShape::Minus => {
            const MINUS_BAR_SPAN: f32 = 0.75;
            let x1 = (field * (1.0 - MINUS_BAR_SPAN)) / 2.0 + stroke / 2.0;
            let x2 = (field * (1.0 + MINUS_BAR_SPAN)) / 2.0 - stroke / 2.0;
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {field} {field}" width="{field}" height="{field}" fill="none"><line x1="{x1}" y1="{center}" x2="{x2}" y2="{center}" stroke="currentColor" stroke-width="{stroke}" stroke-linecap="round"/></svg>"#
            )
        }
    }
}

fn is_renderable_content(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(s) => !s.is_empty(),
        _ => true,
    }
}

/// A profile image, falling back to a second image, initials, then a silhouette.
#[component]
pub fn Avatar(props: AvatarProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let named = move || props.name.get().filter(|s| !s.trim().is_empty());
    let status = AvatarStatus::new();
    let status_label_sig = status.label;
    provide_context(status);
    let name = move || {
        let base = props
            .alt
            .get()
            .filter(|s| !s.trim().is_empty())
            .or_else(named);
        let status_label = status_label_sig.get().filter(|s| !s.trim().is_empty());
        match (base, status_label) {
            (Some(a), Some(b)) => Some(format!("{a}, {b}").into()),
            (a, b) => a.or(b),
        }
    };
    let tip = move || match props.tooltip.get() {
        AvatarTooltip::Enabled(false) => None,
        AvatarTooltip::Enabled(true) => named(),
        AvatarTooltip::Text(s) => (!s.trim().is_empty()).then_some(s),
    };
    let group = use_context::<super::avatar_group::AvatarGroupContext>();
    let group_size = group.as_ref().map(|g| g.size);
    let group_shape = group.as_ref().map(|g| g.shape);
    let group_overlap_memo = group.as_ref().map(|g| g.overlap);
    let resolved_size = move || group_size.map_or_else(|| props.size.get(), |s| s.get());
    let resolved_shape = move || group_shape.map_or_else(|| props.shape.get(), |s| s.get());
    let failed = signal(None::<ImageSrc>);
    let fallback_failed = signal(None::<ImageSrc>);
    let pixels_memo = computed(move || resolved_size().points());
    provide_context(AvatarSizeCtx(pixels_memo));
    let pixels = move || pixels_memo.get();
    let in_group = group.is_some();
    let group_overlap = move || group_overlap_memo.map_or(0., |o| o.get());
    let outer_size = move || {
        if in_group {
            pixels() + GROUP_RING_WIDTH * 2.0
        } else {
            pixels()
        }
    };
    let radius = move || avatar_radius(resolved_shape());
    let picture = move || {
        let content = view()
            .size(relative(1.))
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(theme::neutral)
            .rounded(radius)
            .child(dynamic(move || {
                if let Some(src) = props
                    .src
                    .get()
                    .filter(|s| !s.is_empty() && failed.get().as_ref() != Some(s))
                {
                    return image(src.clone())
                        .size(relative(1.))
                        .object_fit(ResizeMode::Cover)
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
                        .object_fit(ResizeMode::Cover)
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
                svg(ImageSrc::svg_markup(DEFAULT_PERSON_SVG))
                    .size(move || px(pixels() * 0.6))
                    .flex_shrink_0()
                    .text_color(theme::foreground)
                    .accessibility_elements_hidden(true)
                    .into_element()
            }));
        view()
            .relative()
            .flex_shrink_0()
            .size(move || px(outer_size()))
            .rounded(radius)
            .style_with(move |s| {
                if in_group {
                    s.border(px(GROUP_RING_WIDTH))
                        .border_color(theme::surface())
                        .bg(theme::surface())
                } else {
                    s
                }
            })
            .child(content)
            .child(when(
                move || props.status.get().is_some(),
                move || {
                    view()
                        .absolute()
                        .style_with(move |s| {
                            let rtl = is_rtl();
                            match resolved_shape() {
                                AvatarShape::Circle => {
                                    let offset = px(pixels() * CIRCLE_EDGE_OFFSET_RATIO);
                                    let positioned = s.bottom(offset);
                                    if rtl {
                                        positioned
                                            .left(offset)
                                            .translate_x(relative(-0.5))
                                            .translate_y(relative(0.5))
                                    } else {
                                        positioned
                                            .right(offset)
                                            .translate_x(relative(0.5))
                                            .translate_y(relative(0.5))
                                    }
                                }
                                AvatarShape::Rounded | AvatarShape::Square => {
                                    let positioned = s.bottom(px(0.));
                                    if rtl {
                                        positioned
                                            .left(px(0.))
                                            .translate_x(relative(-0.25))
                                            .translate_y(relative(0.25))
                                    } else {
                                        positioned
                                            .right(px(0.))
                                            .translate_x(relative(0.25))
                                            .translate_y(relative(0.25))
                                    }
                                }
                            }
                        })
                        .child(slot(props.status, cx.__host(), "status"))
                },
            ))
    };
    provide_context(AvatarLinkPicture(Rc::new(move || picture().into_element())));
    let selected = computed(|| false);
    let valid_href = move || props.href.get().filter(|s| super::valid_destination(s));
    let interactive_disabled =
        computed(move || props.click_handler.get().is_none() && valid_href().is_none());
    let focus_node = group
        .as_ref()
        .map(|g| g.focus.register(selected, interactive_disabled));
    let group_for_render = group.clone();
    dynamic(move || {
        if let Some(href) = valid_href() {
            if let LinkComponentType::Custom(renderer) =
                crate::use_link_component(props.link_as.get())
            {
                let is_script = matches!(renderer, ContentRenderer::Script(_));
                let render_host = if cx.__host() != 0 {
                    cx.__host()
                } else {
                    use_context::<super::link::LinkRenderHost>().map_or(cx.__host(), |h| h.0)
                };
                let build_link = move |renderer: ContentRenderer<super::link::LinkRenderProps>,
                                       children: NodeContent| {
                    let href = href.clone();
                    dynamic(move || {
                        let target = props.target.get();
                        let rel = super::link::anchor_rel(target.as_deref(), props.rel.get());
                        renderer.render_snapshot(
                            render_host,
                            "avatarLink".into(),
                            super::link::LinkRenderProps {
                                to: Some(LinkDestination::Path(href.clone())),
                                href: Some(LinkDestination::Path(href.clone())),
                                target,
                                rel,
                                label: name(),
                                children: children.clone(),
                                download: None,
                                referrer_policy: None,
                                on_click: props
                                    .click_handler
                                    .get()
                                    .map(super::link::LinkClick::Caller),
                                is_loading: false,
                                is_disabled: false,
                                is_external_link: false,
                                new_tab_label: None,
                                has_underline: false,
                                is_standalone: false,
                                tooltip: tip(),
                                text_type: crate::LinkTextType::default(),
                                display: crate::TextDisplay::Inline,
                                max_lines: 0,
                                color: None,
                                size: None,
                                weight: None,
                            },
                        )
                    })
                };
                // When `src/components/avatar.tsx` supplies `__linkContent` (`<AvatarLinkContent />`),
                // pass that real JS projection element directly as `LinkRenderProps.children` so
                // custom JS router links (`View({ children: p.children })`, `NativeRouterLink`)
                // wrap the Avatar's exact visual box as single owner without overlay duplication.
                // Raw `astryx-nsh/native` callers without `__linkContent` fall back to layering the
                // link over `picture()` with a non-breaking space placeholder.
                let custom_content = if is_script {
                    if let Some(projected) = props.link_content.get_untracked() {
                        build_link(renderer, projected).into_element()
                    } else {
                        view()
                            .relative()
                            .size(move || px(outer_size()))
                            .flex_shrink_0()
                            .child(picture())
                            .child(
                                view()
                                    .absolute()
                                    .inset(px(0.))
                                    .line_height(move || LineHeight::Points(px(outer_size())))
                                    .child(build_link(
                                        renderer,
                                        NodeContent::Text("\u{a0}".into()),
                                    )),
                            )
                            .into_element()
                    }
                } else {
                    build_link(renderer, NodeContent::new(picture)).into_element()
                };
                return if let (Some(g), Some(node)) = (&group_for_render, focus_node) {
                    let delegating = signal(false);
                    let no_inner_focus = signal(false);
                    let g_in = g.clone();
                    node.on_focus_in(move || {
                        g_in.focus.take(node);
                        g_in.focus.focused.set(Some(node));
                    });
                    let g_out = g.clone();
                    node.on_focus_out(move || {
                        if delegating.get_untracked() {
                            delegating.set(false);
                            no_inner_focus.set(true);
                            node.focus();
                            return;
                        }
                        if g_out.focus.focused.try_get() == Some(Some(node)) {
                            g_out.focus.focused.try_set(None);
                        }
                    });
                    let g_stop = g.clone();
                    let g_focus = g.clone();
                    view()
                        .element_ref(&node)
                        .ms(move || px(-group_overlap()))
                        .focusable(move || g_stop.focus.tab_stop().get() == Some(node))
                        .on_focus(move || {
                            g_focus.focus.take(node);
                            g_focus.focus.focused.set(Some(node));
                            if !no_inner_focus.get_untracked() {
                                delegating.set(true);
                                node.focus_past(None, true);
                            }
                        })
                        .on_blur(move || {
                            if delegating.get_untracked() {
                                after_answer(move || {
                                    delegating.try_set(false);
                                });
                            }
                        })
                        .child(custom_content)
                        .into_element()
                } else {
                    custom_content
                };
            }
            let link_focused = signal(false);
            effect(move || {
                if link_focused.get() {
                    for key in ["space", "shift+space"] {
                        on_key_with(
                            key,
                            KeyOptions {
                                for_focus: true,
                                ..Default::default()
                            },
                            |_| {},
                        );
                    }
                }
            });
            let href_for_attr = href.clone();
            let href_for_press = href;
            let root = if let (Some(g), Some(node)) = (&group_for_render, focus_node) {
                g.focus.row(node)
            } else {
                view().focusable(true)
            };
            return interaction::interactive_cursor(root, || true)
                .role(AccessibilityRole::Link)
                .__link_href(Some(href_for_attr))
                .size(move || px(outer_size()))
                .flex_shrink_0()
                .rounded(radius)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_focus(move || link_focused.set(true))
                .on_blur(move || link_focused.set(false))
                .on_press(move |p: &PressEvent| {
                    let event = ButtonClickEvent::new(*p);
                    let handler = props
                        .click_handler
                        .get_untracked()
                        .map(|handler| event.dispatch_to(&handler));
                    let destination = href_for_press.clone();
                    spawn(async move {
                        if let Some(handler) = handler
                            && handler.await.is_err()
                        {
                            return;
                        }
                        if event.action_prevented() {
                            return;
                        }
                        if check_url(&destination).is_ok() {
                            drop(open_url(destination.to_string()));
                        }
                    });
                })
                .ms(move || px(-group_overlap()))
                .optional_label(name)
                .tooltip(super::field::tip(move || tip().unwrap_or_default()))
                .child(picture())
                .into_element();
        }
        let interactive = props.click_handler.get().is_some();
        let root = if interactive {
            let base = if let (Some(g), Some(node)) = (&group_for_render, focus_node) {
                g.focus.row(node)
            } else {
                view().focusable(true)
            };
            interaction::interactive_cursor(base, || true)
                .role(AccessibilityRole::Button)
                .rounded(radius)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_press(move |p: &PressEvent| {
                    super::interactive_card::activate(*p, props.click_handler.get_untracked(), None)
                })
        } else {
            let focusable_for_tip = move || tip().is_some() && !in_group;
            view()
                .role(AccessibilityRole::Image)
                .accessibility_elements_hidden(move || name().is_none())
                .focusable(focusable_for_tip)
                .rounded(radius)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        };
        root.size(move || px(outer_size()))
            .flex_shrink_0()
            .ms(move || px(-group_overlap()))
            .optional_label(name)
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

fn status_dot_colors(variant: &crate::StatusDotVariant) -> (AdaptiveColor, AdaptiveColor) {
    match variant {
        crate::StatusDotVariant::Success => (theme::success(), theme::on_success()),
        crate::StatusDotVariant::Neutral => (theme::surface(), theme::secondary_foreground()),
        crate::StatusDotVariant::Error => (theme::danger(), theme::on_danger()),
        crate::StatusDotVariant::Warning => (theme::warning(), theme::on_warning()),
        crate::StatusDotVariant::Accent => (theme::accent(), theme::on_accent()),
        crate::StatusDotVariant::Custom(name) => (
            theme::adaptive(
                &format!("astryx-status-dot-{name}"),
                theme::secondary_foreground(),
            ),
            theme::surface(),
        ),
    }
}

fn status_dot_glyph(variant: &crate::StatusDotVariant) -> Option<StatusDotGlyphShape> {
    match variant {
        crate::StatusDotVariant::Neutral => Some(StatusDotGlyphShape::Ring),
        crate::StatusDotVariant::Error => Some(StatusDotGlyphShape::Minus),
        _ => None,
    }
}

#[component]
pub fn AvatarStatusDot(props: AvatarStatusDotProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    theme::enable_icon_foreground_inheritance();
    let label = move || props.label.get().filter(|s| !s.trim().is_empty());
    if let Some(status) = use_context::<AvatarStatus>() {
        let owner_id = status.claim();
        let status_label = status.label;
        effect(move || status_label.set(label()));
        cleanup(move || {
            let status = status.clone();
            nsh_core::element::after_render(move || {
                status.release(owner_id);
            });
        });
    }
    let avatar_size_ctx = use_context::<AvatarSizeCtx>();
    let metrics = computed(move || {
        let avatar_px = avatar_size_ctx.map_or_else(|| AvatarSize::Md.points(), |c| c.0.get());
        StatusDotMetrics::for_avatar_size(avatar_px)
    });
    view()
        .flex_shrink_0()
        .rounded_full()
        .items_center()
        .justify_center()
        .size(move || px(metrics.get().dot_size))
        .border(move || px(metrics.get().border_width))
        .border_color(theme::surface)
        .bg(move || status_dot_colors(&props.variant.get()).0)
        .text_color(move || status_dot_colors(&props.variant.get()).1)
        .role(move || {
            if label().is_some() {
                AccessibilityRole::Image
            } else {
                AccessibilityRole::None
            }
        })
        .optional_label(label)
        .child(dynamic(move || {
            let m = metrics.get();
            let has_icon = props
                .icon
                .get()
                .as_ref()
                .is_some_and(is_renderable_content);
            let shows_icon = has_icon && m.icon_size > 0.0;
            if shows_icon {
                return view()
                    .size(px(m.icon_size))
                    .items_center()
                    .justify_center()
                    .accessibility_elements_hidden(true)
                    .child(slot(props.icon, host, "icon"))
                    .into_element();
            }
            if let Some(shape) = status_dot_glyph(&props.variant.get()) {
                let field = m.inner_field();
                let markup = status_dot_glyph_svg(shape, field, m.glyph_stroke);
                let ink = status_dot_colors(&props.variant.get()).1;
                return svg(ImageSrc::svg_markup(&markup))
                    .size(px(field))
                    .flex_shrink_0()
                    .text_color(ink)
                    .accessibility_elements_hidden(true)
                    .into_element();
            }
            view().into_element()
        }))
}
