use crate::{CodeBlockLength, DialogPurpose, SpacingStep, theme};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum BottomSheetHeight {
    Hug,
    #[default]
    Capped,
    Tall,
    Length(CodeBlockLength),
}

impl JsValue for BottomSheetHeight {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("BottomSheetHeight", |_| {
            "export type BottomSheetHeight = 'hug' | 'capped' | 'tall' | number | string;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("hug") => Ok(Self::Hug),
            Some("capped") => Ok(Self::Capped),
            Some("tall") => Ok(Self::Tall),
            _ => CodeBlockLength::from_js(v).map(Self::Length),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Hug => SharedString::new_static("hug").to_js(h),
            Self::Capped => SharedString::new_static("capped").to_js(h),
            Self::Tall => SharedString::new_static("tall").to_js(h),
            Self::Length(len) => len.to_js(h),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BottomSheetSnapPoint {
    Fraction(f32),
    Length(CodeBlockLength),
}

impl BottomSheetSnapPoint {
    fn resolve(&self, viewport_height: f32) -> f32 {
        match self {
            Self::Fraction(f) => (viewport_height * f.clamp(0.1, 0.95)).max(80.),
            Self::Length(len) => match len.length() {
                Some(DefiniteLength::Absolute(AbsoluteLength::Points(p))) => {
                    p.0.clamp(80., viewport_height * 0.95)
                }
                Some(DefiniteLength::Fraction(f)) => {
                    (viewport_height * f.0.clamp(0.1, 0.95)).max(80.)
                }
                _ => viewport_height * 0.5,
            },
        }
    }
}

impl JsValue for BottomSheetSnapPoint {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("BottomSheetSnapPoint", |_| {
            "export type BottomSheetSnapPoint = number | string;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            let f = n as f32;
            if f > 0. && f <= 1. {
                return Ok(Self::Fraction(f));
            }
            return Ok(Self::Length(CodeBlockLength::Points(f)));
        }
        CodeBlockLength::from_js(v).map(Self::Length)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Fraction(f) => (*f).to_js(h),
            Self::Length(len) => len.to_js(h),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct BottomSheetProps {
    pub is_open: Prop<bool>,
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    pub padding: Prop<Option<SpacingStep>>,
    #[prop(default)]
    pub height: Prop<BottomSheetHeight>,
    #[prop(default)]
    pub snap_points: Prop<Vec<BottomSheetSnapPoint>>,
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    #[prop(default = true)]
    pub has_scrim: Prop<bool>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum BottomSheetEvent {
    #[args(event)]
    OpenChange(bool),
}

/// Bottom-anchored modal or non-modal sheet supporting snap points, drag dismissal, and purpose-based close rules.
#[component]
pub fn BottomSheet(props: BottomSheetProps, cx: Scope<BottomSheetEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get() && props.has_scrim.get()
    });
    super::table::reset_table_context();
    super::scrollable_area::reset_container_padding();
    provide_context(None::<super::form_layout::FormDefaults>);

    let padding = move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                px(nsh_core::element::tokens()
                    .number("astryx-bottom-sheet-padding")
                    .unwrap_or(16.))
            })
    };
    super::list::provide_list_padding(padding, padding);

    let active_snap = signal(None::<f32>);
    let drag_start_y = stored(None::<f32>);
    let drag_offset = signal(0.0f32);

    effect(move || {
        if !props.is_open.get() {
            active_snap.set(None);
            drag_offset.set(0.);
            drag_start_y.replace(None);
        }
    });

    let cancel = move || {
        if props.purpose.get_untracked() != DialogPurpose::Required {
            cx.emit(BottomSheetEvent::OpenChange(false));
        }
    };

    let base_max_height = move || {
        let vh = window().height.0.max(320.);
        match props.height.get() {
            BottomSheetHeight::Hug => vh * 0.92,
            BottomSheetHeight::Capped => vh * 0.62,
            BottomSheetHeight::Tall => vh * 0.92,
            BottomSheetHeight::Length(len) => match len.length() {
                Some(DefiniteLength::Absolute(AbsoluteLength::Points(p))) => p.0.min(vh * 0.95),
                Some(DefiniteLength::Fraction(f)) => (vh * f.0).min(vh * 0.95),
                _ => vh * 0.62,
            },
        }
    };

    let panel = move || {
        let grab_bar = view()
            .w_full()
            .h(px(24.))
            .items_center()
            .justify_center()
            .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
                if props.purpose.get_untracked() == DialogPurpose::Info
                    || !props.snap_points.get_untracked().is_empty()
                {
                    claim.claim();
                }
            }))
            .keep_touches(true)
            .on_responder_grant(move |e: &ResponderEvent| {
                drag_start_y.replace(Some(e.gesture.position.y.0));
                drag_offset.set(0.);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                if let Some(start) = drag_start_y.get() {
                    drag_offset.set((e.gesture.position.y.0 - start).max(-80.));
                }
            })
            .on_responder_release(move |_: &ResponderEvent| {
                let delta = drag_offset.get_untracked();
                drag_start_y.replace(None);
                drag_offset.set(0.);
                let vh = window().height.0.max(320.);
                let full_h = base_max_height();
                let current_h = active_snap.get_untracked().unwrap_or(full_h);
                let target_h = current_h - delta;
                let snaps = props.snap_points.get_untracked();
                if !snaps.is_empty() {
                    let mut candidates: Vec<f32> =
                        snaps.iter().map(|s| s.resolve(vh)).collect();
                    candidates.push(full_h);
                    if delta > 100. && props.purpose.get_untracked() == DialogPurpose::Info {
                        cx.emit(BottomSheetEvent::OpenChange(false));
                        return;
                    }
                    if let Some(&nearest) = candidates.iter().min_by(|a, b| {
                        ((*a - target_h).abs()).total_cmp(&((*b - target_h).abs()))
                    }) {
                        active_snap.set(Some(nearest));
                    }
                } else if delta > 80. && props.purpose.get_untracked() == DialogPurpose::Info {
                    cx.emit(BottomSheetEvent::OpenChange(false));
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                drag_start_y.replace(None);
                drag_offset.set(0.);
            })
            .child(
                view()
                    .w(px(36.))
                    .h(px(4.))
                    .rounded_full()
                    .bg(theme::border),
            );

        view()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .items_center()
            .pointer_events(PointerEvents::BoxNone)
            .child(
                view()
                    .w_full()
                    .max_w(px(640.))
                    .rounded_t(px(16.))
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .border_t(px(1.))
                    .border_color(theme::border)
                    .on_press(|| {})
                    .focusable(false)
                    .style_with(move |mut s| {
                        let mh = active_snap.get().unwrap_or_else(base_max_height);
                        let adjusted = (mh - drag_offset.get().max(0.)).max(80.);
                        s = s.max_h(px(adjusted));
                        if matches!(props.height.get(), BottomSheetHeight::Tall)
                            || active_snap.get().is_some()
                        {
                            s = s.h(px(adjusted));
                        }
                        s
                    })
                    .child(grab_bar)
                    .child(
                        scroll()
                            .w_full()
                            .style_with(move |s| {
                                let mh = active_snap.get().unwrap_or_else(base_max_height);
                                let body_max = (mh - drag_offset.get().max(0.) - 24.).max(56.);
                                if matches!(props.height.get(), BottomSheetHeight::Tall)
                                    || active_snap.get().is_some()
                                {
                                    s.h(px(body_max))
                                } else {
                                    s.max_h(px(body_max))
                                }
                            })
                            .child(
                                view()
                                    .px(padding)
                                    .pb(padding)
                                    .pt(move || px((padding().0 - 8.).max(0.)))
                                    .child(props.children),
                            ),
                    ),
            )
    };

    when(
        move || props.is_open.get(),
        move || {
            dynamic(move || {
                let role = move || {
                    if props.has_scrim.get() && props.purpose.get() == DialogPurpose::Required {
                        AccessibilityRole::AlertDialog
                    } else {
                        AccessibilityRole::Dialog
                    }
                };
                if props.has_scrim.get() {
                    nsh_base::dialog()
                        .animation(ModalAnimation::None)
                        .label(props.label)
                        .role(role)
                        .close_on_escape(false)
                        .close_on_backdrop_press(false)
                        .close_on_swipe(false)
                        .on_cancel(cancel)
                        .flex_1()
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .bg(AdaptiveColor::rgb(0, 0).opacity(0.4))
                                .on_press(move || {
                                    if props.purpose.get() == DialogPurpose::Info {
                                        cx.emit(BottomSheetEvent::OpenChange(false));
                                    }
                                })
                                .focusable(false),
                        )
                        .child(panel())
                        .child(announcements.region())
                        .into_element()
                } else {
                    nsh_core::element::overlay()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .label(props.label)
                        .role(role)
                        .on_cancel(cancel)
                        .child(panel())
                        .into_element()
                }
            })
        },
    )
}
