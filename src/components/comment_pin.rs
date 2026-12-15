//! Avatar-first annotation anchor for a single thread or a grouped set of threads.
use super::{
    field::{effective_rtl, inline_row, tip},
    interaction::{self, DisabledTabStop, InteractiveChromeOptions},
};
use crate::{
    AvatarSize, AvatarTooltip, ButtonClickHandler, IconSize, NodeContent, StatusDotVariant, theme,
};
use nsh_core::{
    BoxShadow, Color, Cursor, LineHeight,
    element::{ImageSrc, JsHost, JsIn, JsOwned, JsValue, PropError, StyleRefinement, TsTypes},
    prelude::*,
};

/// A person or agent who writes comments, reacts, or acts on the item.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct CommentUser {
    /// Stable host-owned id, used for participant equality.
    pub id: SharedString,
    /// Full display name.
    pub name: SharedString,
    /// `"person"` or `"agent"`; the pin draws every participant the same way.
    pub kind: Option<SharedString>,
    /// Optional profile URL.
    pub href: Option<SharedString>,
    /// Profile picture or agent logo source.
    pub src: Option<SharedString>,
}

impl CommentUser {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ..Default::default()
        }
    }

    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.kind = Some(kind.into());
        self
    }
}

/// Pin height on the element-size scale: `sm` 28px, `md` 32px, `lg` 36px.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CommentPinSize {
    #[default]
    Sm,
    Md,
    Lg,
}

impl JsValue for CommentPinSize {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("CommentPinSize", |_| {
            "export type CommentPinSize = \"sm\" | \"md\" | \"lg\";".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(match value.as_string().as_deref() {
            Some("md") => Self::Md,
            Some("lg") => Self::Lg,
            _ => Self::Sm,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        SharedString::new_static(match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        })
        .to_js(host)
    }
}

impl CommentPinSize {
    fn height(self) -> Points {
        px(match self {
            Self::Sm => 28.,
            Self::Md => 32.,
            Self::Lg => 36.,
        })
    }

    fn face(self) -> Points {
        px(match self {
            Self::Sm => 20.,
            Self::Md => 24.,
            Self::Lg => 28.,
        })
    }

    fn overflow_icon(self) -> IconSize {
        match self {
            Self::Sm | Self::Md => IconSize::Xsm,
            Self::Lg => IconSize::Sm,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommentPinProps {
    /// Accessible action name and visual hover/focus tooltip.
    pub label: Prop<SharedString>,
    /// Ordered participants, lead first.
    pub participants: Prop<Vec<CommentUser>>,
    /// Pin height on the element-size scale. Defaults to `"sm"`.
    #[prop(default)]
    pub size: Prop<CommentPinSize>,
    /// Total number of threads represented by this marker. Defaults to 1.
    #[prop(default = 1.0)]
    pub thread_count: Prop<f64>,
    /// Represented threads with unread activity. Defaults to 0.
    #[prop(default)]
    pub unread_count: Prop<f64>,
    /// Draws the marker as the current annotation target. Visual only.
    #[prop(default)]
    pub is_highlighted: Prop<bool>,
    /// Whether activation is unavailable.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Receives the native click event when the pin is activated.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
}

fn popover_surface() -> AdaptiveColor {
    theme::adaptive("astryx-background-popover", theme::surface())
}

fn shadow_med(style: StyleRefinement, highlighted: bool) -> StyleRefinement {
    let dark = theme::is_dark();
    let shadow = |(offset, blur, light_alpha, dark_alpha): (f32, f32, u32, u32)| BoxShadow {
        offset_x: px(0.0),
        offset_y: px(offset),
        blur: px(blur),
        spread: px(0.0),
        color: Color::rgba(0, 0, 0, if dark { dark_alpha as u8 } else { light_alpha as u8 }),
        inset: false,
    };
    let mut layers = Vec::new();
    if highlighted {
        let accent = theme::accent();
        let color = if dark { accent.dark } else { accent.light };
        layers.push(BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(0.0),
            spread: px(2.0),
            color: Color::from(color),
            inset: false,
        });
    }
    layers.push(shadow((2.0, 4.0, 13, 89)));
    layers.push(shadow((4.0, 12.0, 26, 128)));
    layers.push(BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(0.0),
        spread: px(1.0),
        color: Color::rgba(255, 255, 255, if dark { 31 } else { 0 }),
        inset: true,
    });
    style.shadow(layers)
}

fn distinct_participants(participants: &[CommentUser], limit: usize) -> Vec<CommentUser> {
    let mut result = Vec::new();
    for participant in participants {
        if result.iter().any(|seen: &CommentUser| seen.id == participant.id) {
            continue;
        }
        result.push(participant.clone());
        if result.len() == limit {
            break;
        }
    }
    result
}

fn valid_thread_count(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value >= 1.0
}

fn valid_unread_count(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value >= 0.0
}

/// Avatar-first annotation anchor for one thread or a caller-defined group.
#[component]
pub fn CommentPin(props: CommentPinProps) -> impl IntoElement {
    let disabled = move || props.is_disabled.get();
    let size = move || props.size.get();
    let thread_count = move || {
        let value = props.thread_count.get();
        if valid_thread_count(value) {
            value.min(i32::MAX as f64) as i32
        } else {
            1
        }
    };
    let unread_count = move || {
        let value = props.unread_count.get();
        if valid_unread_count(value) {
            (value.min(thread_count() as f64)) as i32
        } else {
            0
        }
    };
    let is_grouped = move || thread_count() > 1;
    let has_unread = move || unread_count() > 0;
    let highlighted = move || props.is_highlighted.get();

    let avatars = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
        .style_when(is_grouped, |s| s.ms(px(-2.)))
        .child(dynamic(move || {
            let participants = props.participants.get();
            let grouped = is_grouped();
            let face = size().face();
            let avatar_size = AvatarSize::Points(face.0);
            if grouped {
                let distinct = distinct_participants(&participants, usize::MAX);
                let has_overflow = distinct.len() > 3;
                let visible: Vec<CommentUser> = if has_overflow {
                    distinct[..2].to_vec()
                } else if distinct.is_empty() {
                    vec![CommentUser::default()]
                } else {
                    distinct.clone()
                };
                let overflow_count = if has_overflow {
                    distinct.len() - 2
                } else {
                    0
                };
                let rtl = effective_rtl();
                let mut group = crate::avatar_group().size(avatar_size);
                let overflow = || {
                    let icon = crate::icon("moreHorizontal")
                        .size(size().overflow_icon())
                        .color(crate::IconColor::Secondary);
                    crate::avatar_group_overflow()
                        .count(overflow_count as i32)
                        .children(Some(NodeContent::element(
                            view()
                                .absolute()
                                .inset(px(0.))
                                .items_center()
                                .justify_center()
                                .child(icon),
                        )))
                };
                let mut order: Vec<&CommentUser> = if rtl {
                    visible.iter().rev().collect()
                } else {
                    visible.iter().collect()
                };
                if rtl && overflow_count > 0 {
                    group = group.child(overflow());
                }
                for participant in order.drain(..) {
                    group = group.child(
                        crate::avatar()
                            .name(participant.name.clone())
                            .src(participant.src.clone().map(ImageSrc::from))
                            .size(avatar_size)
                            .tooltip(AvatarTooltip::Enabled(false)),
                    );
                }
                if !rtl && overflow_count > 0 {
                    group = group.child(overflow());
                }
                return group.into_element();
            }

            let lead = participants.first().cloned().unwrap_or_default();
            crate::avatar()
                .name(lead.name)
                .src(lead.src.map(ImageSrc::from))
                .size(avatar_size)
                .tooltip(AvatarTooltip::Enabled(false))
                .into_element()
        }));

    let trailing = when(
        move || is_grouped() || has_unread(),
        move || {
            view()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .pe(px(4.))
                .accessibility_elements_hidden(true)
                .style_with(move |s| inline_row(s, effective_rtl()))
                .child(when(is_grouped, move || {
                    text(move || thread_count().to_string())
                        .tabular_nums()
                        .text_color(theme::secondary_foreground)
                }))
                .child(when(has_unread, move || {
                    crate::status_dot()
                        .variant(StatusDotVariant::Accent)
                        .label("")
                }))
        },
    );

    let marker = interaction::interactive_chrome(
        view()
            .relative()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .app_class("w-fit")
            .role(AccessibilityRole::Button)
            .label(props.label)
            .optional_accessibility_description(move || {
                interaction::disabled_accessibility_description(disabled(), None, None)
            })
            .focusable(true)
            .border(px(1.))
            .border_color(AdaptiveColor::TRANSPARENT)
            .bg(popover_surface)
            .text_color(theme::secondary_foreground)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(12.))
            .line_height(LineHeight::Points(px(16.)))
            .whitespace_nowrap()
            .select_none()
            .rounded(move || px(size().height().0 / 2.))
            .tooltip(tip(move || {
                if props.is_disabled.get() {
                    SharedString::default()
                } else {
                    props.label.get()
                }
            }))
            .style_with(move |s| {
                let rtl = effective_rtl();
                let h = size().height().0;
                let face = size().face().0;
                let padding = ((h - face) / 2.0 - 1.0).max(0.0);
                let mut s = inline_row(
                    theme::transition_colors(s, theme::MotionSpec::FAST)
                        .h(px(h))
                        .min_w(px(h))
                        .p(px(padding)),
                    rtl,
                );
                if rtl {
                    s = s.rounded_br(px(2.));
                } else {
                    s = s.rounded_bl(px(2.));
                }
                if is_grouped() || has_unread() {
                    s = s.justify_start().gap(px(4.));
                } else {
                    s = s.justify_center();
                }
                shadow_med(s, highlighted())
            })
            .style_when(disabled, |s| s.opacity(0.5).cursor(Cursor::Default))
            .on_press(move |press: &PressEvent| {
                if disabled() {
                    return;
                }
                super::interactive_card::activate(
                    *press,
                    props.click_handler.get_untracked(),
                    None,
                );
            })
            .child(avatars)
            .child(trailing),
        move || !disabled(),
        popover_surface,
        InteractiveChromeOptions::default(),
    );
    interaction::apply_disabled_contract_with_keys(
        marker,
        disabled,
        DisabledTabStop::Focusable,
        || KeyCapture::None,
    )
}
