use super::chat::slot;
use crate::{NodeContent, theme};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, idiom},
    platform::Idiom,
    prelude::*,
};

#[derive(Default, Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum OverlayShowOn {
    #[default]
    Always,
    Hover,
    Focus,
    #[prop(rename = "hover-or-focus")]
    HoverOrFocus,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum OverlayPosition {
    #[default]
    Fill,
    Bottom,
    Top,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum OverlayScrim {
    #[default]
    Dark,
    Light,
    None,
}
impl JsValue for OverlayScrim {
    fn ts_type(_: &mut TsTypes) -> String {
        "'dark' | 'light' | false".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match (v.as_bool(), v.as_string().as_deref()) {
            (Some(false), _) => Ok(Self::None),
            (_, Some("dark")) => Ok(Self::Dark),
            (_, Some("light")) => Ok(Self::Light),
            _ => Err(v.expected("dark, light or false")),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::None => false.to_js(h),
            Self::Dark => SharedString::new_static("dark").to_js(h),
            Self::Light => SharedString::new_static("light").to_js(h),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct OverlayProps {
    pub children: Prop<Option<NodeContent>>,
    pub content: Prop<NodeContent>,
    #[prop(default)]
    pub show_on: Prop<OverlayShowOn>,
    pub is_open: Prop<Option<bool>>,
    #[prop(default)]
    pub scrim: Prop<OverlayScrim>,
    #[prop(default)]
    pub position: Prop<OverlayPosition>,
    #[prop(default = Align::End)]
    pub align: Prop<Align>,
    #[doc(hidden)]
    #[prop(default, rename = "__scrimHost")]
    pub scrim_host: Prop<bool>,
}

#[component]
pub fn Overlay(props: OverlayProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::selectable_card::reset_selectable_card_group();
    let outer_media = use_context::<super::media_theme::MediaThemeScope>();
    if props.scrim_host.get_untracked() {
        let side = computed(move || match props.scrim.get() {
            OverlayScrim::Dark => Some(super::media_theme::ResolvedMediaSide::Dark),
            OverlayScrim::Light => Some(super::media_theme::ResolvedMediaSide::Light),
            OverlayScrim::None => outer_media.and_then(|scope| scope.0.get()),
        });
        provide_context(super::media_theme::MediaThemeScope(side));
        return dynamic(move || props.content.get().render(cx.__host(), "content"))
            .into_element();
    }
    theme::enable_icon_foreground_inheritance();
    let anchor = element_ref();
    let focused = signal(false);
    let hovered = signal(false);
    let tapped = signal(false);
    anchor.on_focus_in(move || focused.set(true));
    anchor.on_focus_out(move || focused.set(false));
    let touch = move || matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let shows_on_hover = move || {
        matches!(
            props.show_on.get(),
            OverlayShowOn::Hover | OverlayShowOn::HoverOrFocus
        )
    };
    let shown = computed(move || {
        props
            .is_open
            .get()
            .unwrap_or_else(|| match props.show_on.get() {
                OverlayShowOn::Always => true,
                OverlayShowOn::Focus => focused.get(),
                _ if touch() => tapped.get(),
                _ => hovered.get() || focused.get(),
            })
    });
    let surface_height = signal(px(0.));
    let surface = move || {
        let side = computed(move || match props.scrim.get() {
            OverlayScrim::Dark => Some(super::media_theme::ResolvedMediaSide::Dark),
            OverlayScrim::Light => Some(super::media_theme::ResolvedMediaSide::Light),
            OverlayScrim::None => outer_media.and_then(|scope| scope.0.get()),
        });
        provide_context(super::media_theme::MediaThemeScope(side));
        view()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .gap(px(8.))
            .p(px(12.))
            .text_color(theme::foreground)
            .disabled(move || props.is_open.get() == Some(false))
            .accessibility_elements_hidden(move || props.is_open.get() == Some(false))
            .on_layout(move |b: &Bounds<Points>| surface_height.set(b.size.height))
            .style_with(move |mut s| {
                let pos = props.position.get();
                let is_shown = shown.get();
                s = match pos {
                    OverlayPosition::Fill => s.inset_0(),
                    OverlayPosition::Top => s.top(px(0.)),
                    OverlayPosition::Bottom => s.bottom(px(0.)),
                };
                s = match props.align.get() {
                    Align::Start => s.items_start(),
                    Align::Center => s.items_center().justify_center(),
                    Align::End => s.items_end(),
                };
                let slide_y = if is_shown || reduce_motion() {
                    0.0_f32
                } else {
                    match pos {
                        OverlayPosition::Fill => 0.0_f32,
                        OverlayPosition::Top => -1.0_f32,
                        OverlayPosition::Bottom => 1.0_f32,
                    }
                };
                theme::transition_surface(s, theme::MotionSpec::FAST)
                    .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                    .translate_y(relative(slide_y))
                    .pointer_events(if is_shown {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    })
            })
            .bg(move || match props.scrim.get() {
                OverlayScrim::None => AdaptiveColor::TRANSPARENT,
                OverlayScrim::Dark => {
                    theme::adaptive("astryx-overlay", AdaptiveColor::rgb(0, 0).opacity(0.55))
                }
                OverlayScrim::Light => AdaptiveColor::rgb(0xffffff, 0xffffff).opacity(0.6),
            })
            .child(dynamic(move || {
                props.content.get().render(cx.__host(), "content")
            }))
    };
    let root = view()
        .element_ref(&anchor)
        .relative()
        .overflow_hidden()
        .app_class("rounded-[inherit]")
        .text_color(theme::foreground)
        .style_with(move |s| {
            if shown.get()
                && props.position.get() != OverlayPosition::Fill
                && surface_height.get() > px(0.)
            {
                s.min_h(surface_height.get())
            } else {
                s
            }
        })
        .on_mouse_enter(move |_: &nsh_core::MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &nsh_core::MouseEvent| hovered.set(false))
        .child(slot(props.children, cx.__host(), "children"))
        .child(when(|| true, surface));
    if touch() {
        super::interaction::non_button_pointer_activate(root, || false, move |_: &PressEvent| {
            if props.is_open.get_untracked().is_none() && shows_on_hover() {
                tapped.set(!tapped.get_untracked());
            }
        })
        .into_element()
    } else {
        root.into_element()
    }
}
