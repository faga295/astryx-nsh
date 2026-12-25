use super::{
    collection_focus,
    field::{effective_rtl, local},
    interaction,
};
use crate::{ButtonSize, ButtonVariant, IconSize, NodeContent, theme};
use nsh_core::{
    ResizeMode, WheelEvent,
    element::{ImageSrc, JsHost, JsIn, JsOwned, PropError, TsTypes, video},
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum LightboxMediaType {
    #[default]
    Image,
    Video,
}

/// Media source accepted by `Lightbox`: keeps full `ImageSrc` support while also
/// preserving the raw URL string for `<Video>` playback.
#[derive(Clone, Debug, PartialEq)]
pub struct LightboxMediaSrc {
    pub image: ImageSrc,
    pub url: SharedString,
}

impl From<SharedString> for LightboxMediaSrc {
    fn from(url: SharedString) -> Self {
        Self {
            image: ImageSrc::from(url.clone()),
            url,
        }
    }
}

impl From<String> for LightboxMediaSrc {
    fn from(url: String) -> Self {
        Self::from(SharedString::from(url))
    }
}

impl From<&'static str> for LightboxMediaSrc {
    fn from(url: &'static str) -> Self {
        Self::from(SharedString::new_static(url))
    }
}

impl JsValue for LightboxMediaSrc {
    fn ts_type(types: &mut TsTypes) -> String {
        ImageSrc::ts_type(types)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let url = if let Some(s) = value.as_string() {
            SharedString::from(s)
        } else if let Ok(json) = value.to_json() {
            json.get("uri")
                .and_then(|u| u.as_str())
                .map(|s| SharedString::from(s.to_owned()))
                .unwrap_or_default()
        } else {
            SharedString::default()
        };
        let image = ImageSrc::from_js(value)?;
        Ok(Self { image, url })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.image.to_js(host)
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct LightboxMedia {
    pub src: LightboxMediaSrc,
    pub alt: SharedString,
    pub caption: Option<NodeContent>,
    #[prop(rename = "type")]
    pub media_type: Option<LightboxMediaType>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightboxMediaList(pub Vec<LightboxMedia>);

impl JsValue for LightboxMediaList {
    fn ts_type(t: &mut TsTypes) -> String {
        let m = LightboxMedia::ts_type(t);
        format!("{m} | {m}[]")
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Ok(list) = Vec::<LightboxMedia>::from_js(v) {
            return Ok(Self(list));
        }
        LightboxMedia::from_js(v).map(|single| Self(vec![single]))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(h)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct LightboxProps {
    pub is_open: Prop<bool>,
    pub media: Prop<LightboxMediaList>,
    pub index: Prop<Option<u32>>,
    #[prop(default)]
    pub default_index: Prop<u32>,
    #[prop(default)]
    pub has_zoom: Prop<bool>,
    #[prop(default)]
    pub has_auto_play: Prop<bool>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum LightboxEvent {
    #[args(event)]
    OpenChange(bool),
    #[args(event)]
    IndexChange(u32),
}

/// Fullscreen modal viewer for single images or multi-item galleries with keyboard navigation and zoom controls.
#[component]
pub fn Lightbox(props: LightboxProps, cx: Scope<LightboxEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || props.is_open.get());
    let internal_index = signal(props.default_index.get_untracked());
    let zoom = signal(1.0f32);
    let pan_x = signal(0.0f32);
    let pan_y = signal(0.0f32);
    let dismiss_y = signal(0.0f32);
    let dragging = signal(false);
    let drag_origin = stored(None::<(f32, f32, f32, f32)>);
    let stage_size = signal((800.0f32, 600.0f32));

    let items = computed(move || props.media.get().0);
    let count = computed(move || items.get().len());
    let active_index = computed(move || {
        let len = count.get();
        if len == 0 {
            return 0;
        }
        let raw = props.index.get().unwrap_or_else(|| internal_index.get()) as usize;
        raw.min(len - 1)
    });
    let presence = theme::LayerPresence::new(
        move || props.is_open.get() && count.get() > 0,
        theme::DURATION_EXIT,
        false,
    );

    let clamp_pan = move |x: f32, y: f32, z: f32| -> (f32, f32) {
        if z <= 1.0 {
            return (0.0, 0.0);
        }
        let (sw, sh) = stage_size.get_untracked();
        let max_x = (sw * (z - 1.0) * 0.5).max(0.0);
        let max_y = (sh * (z - 1.0) * 0.5).max(0.0);
        (x.clamp(-max_x, max_x), y.clamp(-max_y, max_y))
    };

    effect(move || {
        let _ = (props.is_open.get(), active_index.get());
        zoom.set(1.0);
        pan_x.set(0.0);
        pan_y.set(0.0);
        dismiss_y.set(0.0);
        dragging.set(false);
        drag_origin.replace(None);
    });

    let close = move || cx.emit(LightboxEvent::OpenChange(false));

    let go_to = move |next: usize| {
        let len = count.get_untracked();
        if len == 0 {
            return;
        }
        let clamped = next.min(len - 1) as u32;
        if props.index.get_untracked().is_none() {
            internal_index.set(clamped);
        }
        cx.emit(LightboxEvent::IndexChange(clamped));
    };

    let step = move |delta: isize| {
        let len = count.get_untracked();
        if len <= 1 {
            return;
        }
        let cur = active_index.get_untracked() as isize;
        let next = (cur + delta).clamp(0, (len - 1) as isize) as usize;
        if next != active_index.get_untracked() {
            go_to(next);
        }
    };

    let current_is_image = move || {
        items
            .get_untracked()
            .get(active_index.get_untracked())
            .is_some_and(|m| m.media_type.unwrap_or_default() == LightboxMediaType::Image)
    };

    let adjust_zoom = move |next: f32| {
        if !props.has_zoom.get_untracked() || !current_is_image() {
            return;
        }
        let clamped = next.clamp(1.0, 3.0);
        zoom.set(clamped);
        let (cx_pan, cy_pan) = clamp_pan(pan_x.get_untracked(), pan_y.get_untracked(), clamped);
        pan_x.set(cx_pan);
        pan_y.set(cy_pan);
    };

    let toggle_zoom = move || {
        if !props.has_zoom.get_untracked() || !current_is_image() {
            return;
        }
        if zoom.get_untracked() > 1.01 {
            adjust_zoom(1.0);
        } else {
            adjust_zoom(2.0);
        }
    };

    let pan_by = move |dx: f32, dy: f32| {
        let z = zoom.get_untracked();
        if z <= 1.01 {
            return;
        }
        let (nx, ny) = clamp_pan(pan_x.get_untracked() + dx, pan_y.get_untracked() + dy, z);
        pan_x.set(nx);
        pan_y.set(ny);
    };

    let host = cx.__host();

    when(
        move || presence.rendered.get(),
        move || {
            provide_context(super::media_theme::MediaThemeScope(computed(|| {
                Some(super::media_theme::ResolvedMediaSide::Dark)
            })));
            let closing = move || !props.is_open.get() && presence.rendered.get();
            collection_focus::bind("left", move || {
                if zoom.get_untracked() > 1.01 {
                    pan_by(60.0, 0.0);
                } else {
                    step(if effective_rtl() { 1 } else { -1 });
                }
            });
            collection_focus::bind("right", move || {
                if zoom.get_untracked() > 1.01 {
                    pan_by(-60.0, 0.0);
                } else {
                    step(if effective_rtl() { -1 } else { 1 });
                }
            });
            collection_focus::bind("up", move || {
                if zoom.get_untracked() > 1.01 {
                    pan_by(0.0, 60.0);
                }
            });
            collection_focus::bind("down", move || {
                if zoom.get_untracked() > 1.01 {
                    pan_by(0.0, -60.0);
                }
            });
            collection_focus::bind("plus", move || adjust_zoom(zoom.get_untracked() + 0.5));
            collection_focus::bind("=", move || adjust_zoom(zoom.get_untracked() + 0.5));
            collection_focus::bind("-", move || adjust_zoom(zoom.get_untracked() - 0.5));
            collection_focus::bind("0", move || adjust_zoom(1.0));

            let current = computed(move || {
                let list = items.get();
                list.get(active_index.get()).cloned()
            });
            let dialog_label = move || -> SharedString {
                current
                    .get()
                    .map(|m| m.alt)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| local("Media viewer", "媒体预览").into())
            };
            let is_image = computed(move || {
                current
                    .get()
                    .and_then(|m| m.media_type)
                    .unwrap_or_default()
                    == LightboxMediaType::Image
            });
            let has_prev = computed(move || active_index.get() > 0);
            let has_next = computed(move || active_index.get() + 1 < count.get());
            let dismiss_fade = move || {
                (1.0 - (dismiss_y.get().abs() / 260.0).clamp(0.0, 0.75)).max(0.25)
            };

            nsh_base::dialog()
                .animation(ModalAnimation::None)
                .label(dialog_label)
                .role(AccessibilityRole::Dialog)
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .pointer_events(move || {
                    if closing() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .accessibility_elements_hidden(closing)
                .on_cancel(close)
                .flex_1()
                .child(interaction::non_button_pointer_activate(
                    view()
                        .absolute()
                        .inset_0()
                        .accessibility_elements_hidden(true)
                        .backdrop_blur(px(2.))
                        .bg(|| {
                            theme::adaptive(
                                "astryx-overlay",
                                AdaptiveColor::new(rgb(0).opacity(0.5), rgb(0).opacity(0.8)),
                            )
                        })
                        .style_with(move |s| {
                            let target = if presence.entered.get() { dismiss_fade() } else { 0.0_f32 };
                            if dragging.get() {
                                s.transition_none().opacity(target)
                            } else {
                                theme::transition_opacity(s, theme::MotionSpec::MEDIUM)
                                    .opacity(target)
                            }
                        }),
                    || false,
                    move |_: &PressEvent| close(),
                ))
                .child(
                    view()
                        .flex_1()
                        .size_full()
                        .p(px(16.))
                        .justify_between()
                        .pointer_events(PointerEvents::BoxNone)
                        .style_with(move |s| {
                            let target = if presence.entered.get() { dismiss_fade() } else { 0.0_f32 };
                            if dragging.get() {
                                s.transition_none().opacity(target)
                            } else {
                                theme::transition_opacity(s, theme::MotionSpec::MEDIUM)
                                    .opacity(target)
                            }
                        })
                        .child(
                            view()
                                .z_index(1)
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .pointer_events(PointerEvents::BoxNone)
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        view()
                                            .rounded_full()
                                            .px(px(8.))
                                            .py(px(2.))
                                            .bg(AdaptiveColor::new(
                                                rgb(0).opacity(0.75),
                                                rgb(0).opacity(0.75),
                                            ))
                                            .child(
                                                text(move || {
                                                    format!("{} / {}", active_index.get() + 1, count.get())
                                                })
                                                .text_size(px(14.))
                                                .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff)),
                                            )
                                    },
                                ))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(when(
                                            move || props.has_zoom.get() && is_image.get(),
                                            move || {
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(4.))
                                                    .child(
                                                        crate::button(local("Zoom out", "缩小"))
                                                            .variant(ButtonVariant::Secondary)
                                                            .size(ButtonSize::Sm)
                                                            .is_disabled(move || zoom.get() <= 1.0)
                                                            .on_click(move || {
                                                                adjust_zoom(
                                                                    zoom.get_untracked() - 0.5,
                                                                )
                                                            }),
                                                    )
                                                    .child(
                                                        text(move || {
                                                            format!(
                                                                "{}%",
                                                                (zoom.get() * 100.).round() as i32
                                                            )
                                                        })
                                                        .text_size(px(12.))
                                                        .text_color(AdaptiveColor::rgb(
                                                            0xffffff, 0xffffff,
                                                        )),
                                                    )
                                                    .child(
                                                        crate::button(local("Zoom in", "放大"))
                                                            .variant(ButtonVariant::Secondary)
                                                            .size(ButtonSize::Sm)
                                                            .is_disabled(move || zoom.get() >= 3.0)
                                                            .on_click(move || {
                                                                adjust_zoom(
                                                                    zoom.get_untracked() + 0.5,
                                                                )
                                                            }),
                                                    )
                                            },
                                        ))
                                        .child(
                                            view()
                                                .rounded_full()
                                                .bg(AdaptiveColor::new(
                                                    rgb(0).opacity(0.75),
                                                    rgb(0).opacity(0.75),
                                                ))
                                                .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                                .child(
                                                    crate::icon_button(
                                                        local("Close lightbox", "关闭预览"),
                                                        NodeContent::new(|| {
                                                            crate::icon("close")
                                                                .size(IconSize::Sm)
                                                                .color(crate::IconColor::Inherit)
                                                        }),
                                                    )
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(close),
                                            )
                                        ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_h(px(0.))
                                .overflow_hidden()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.))
                                .pointer_events(PointerEvents::BoxNone)
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        view()
                                            .rounded_full()
                                            .bg(AdaptiveColor::new(
                                                rgb(0).opacity(0.75),
                                                rgb(0).opacity(0.75),
                                            ))
                                            .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                            .child(
                                                crate::icon_button(
                                                    local("Previous item", "上一项"),
                                                    NodeContent::new(|| {
                                                        crate::icon(move || {
                                                            if effective_rtl() {
                                                                "chevronRight"
                                                            } else {
                                                                "chevronLeft"
                                                            }
                                                        })
                                                        .size(IconSize::Sm)
                                                        .color(crate::IconColor::Inherit)
                                                    }),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Md)
                                                .is_disabled(move || !has_prev.get())
                                                .on_click(move || step(-1)),
                                            )
                                    },
                                ))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Group)
                                        .flex_1()
                                        .h_full()
                                        .min_h(px(0.))
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .items_center()
                                        .justify_center()
                                        .pointer_events(move || {
                                            if is_image.get() && props.has_zoom.get() {
                                                PointerEvents::Auto
                                            } else {
                                                PointerEvents::BoxNone
                                            }
                                        })
                                        .focusable(move || props.has_zoom.get() && is_image.get())
                                        .focus_visible(|s| {
                                            interaction::focus_ring_style(
                                                s,
                                                interaction::FocusRingTone::Accent,
                                            )
                                        })
                                        .cursor(move || {
                                            if !is_image.get() || !props.has_zoom.get() {
                                                Cursor::Default
                                            } else if zoom.get() > 1.01 {
                                                if dragging.get() {
                                                    Cursor::Grabbing
                                                } else {
                                                    Cursor::Grab
                                                }
                                            } else {
                                                Cursor::ZoomIn
                                            }
                                        })
                                        .on_layout(move |b: &Bounds<Points>| {
                                            stage_size.set((
                                                b.size.width.0.max(160.),
                                                b.size.height.0.max(120.),
                                            ));
                                        })
                                        .on_key_down(move |ev: &KeyEvent| {
                                            if !ev.repeat
                                                && !ev.default_prevented
                                                && is_image.get_untracked()
                                                && props.has_zoom.get_untracked()
                                                && interaction::is_activation_key(ev.key.as_ref())
                                            {
                                                toggle_zoom();
                                            }
                                        })
                                        .on_wheel(move |ev: &WheelEvent| {
                                            if !is_image.get_untracked()
                                                || !props.has_zoom.get_untracked()
                                            {
                                                return;
                                            }
                                            let (dx, dy) = ev.delta.xy();
                                            if ev.modifiers.ctrl || ev.modifiers.cmd {
                                                let factor = (-dy * 0.01).clamp(-0.5, 0.5);
                                                adjust_zoom(zoom.get_untracked() + factor);
                                            } else if zoom.get_untracked() > 1.01 {
                                                pan_by(-dx, -dy);
                                            }
                                        })
                                        .claim_touches(TouchClaim::on_move().ask(
                                            move |claim: &ClaimRequest| {
                                                if is_image.get_untracked() {
                                                    claim.claim();
                                                }
                                            },
                                        ))
                                        .keep_touches(true)
                                        .on_responder_grant(move |e: &ResponderEvent| {
                                            dragging.set(true);
                                            drag_origin.replace(Some((
                                                e.gesture.position.x.0,
                                                e.gesture.position.y.0,
                                                pan_x.get_untracked(),
                                                pan_y.get_untracked(),
                                            )));
                                        })
                                        .on_responder_move(move |e: &ResponderEvent| {
                                            if let Some((sx, sy, ox, oy)) = drag_origin.get() {
                                                let dx = e.gesture.position.x.0 - sx;
                                                let dy = e.gesture.position.y.0 - sy;
                                                let z = zoom.get_untracked();
                                                if z > 1.01 {
                                                    let (nx, ny) = clamp_pan(ox + dx, oy + dy, z);
                                                    pan_x.set(nx);
                                                    pan_y.set(ny);
                                                } else {
                                                    dismiss_y.set(dy.max(0.0));
                                                }
                                            }
                                        })
                                        .on_responder_release(move |_: &ResponderEvent| {
                                            dragging.set(false);
                                            drag_origin.replace(None);
                                            let dy = dismiss_y.get_untracked();
                                            if zoom.get_untracked() <= 1.01 && dy > 100.0 {
                                                dismiss_y.set(0.0);
                                                close();
                                            } else {
                                                dismiss_y.set(0.0);
                                            }
                                        })
                                        .on_responder_terminate(move |_: &ResponderEvent| {
                                            dragging.set(false);
                                            drag_origin.replace(None);
                                            dismiss_y.set(0.0);
                                        })
                                        .child(dynamic(move || {
                                            let Some(media) = current.get() else {
                                                return view().into_element();
                                            };
                                            if media.media_type.unwrap_or_default()
                                                == LightboxMediaType::Video
                                            {
                                                let url = media.src.url.to_string();
                                                video(url)
                                                    .paused(move || !props.has_auto_play.get())
                                                    .controls(true)
                                                    .w_full()
                                                    .h_full()
                                                    .max_w(relative(1.0))
                                                    .max_h(relative(1.0))
                                                    .rounded(theme::radius_inner)
                                                    .label(media.alt)
                                                    .into_element()
                                            } else {
                                                let media_entered = signal(reduce_motion());
                                                let media_task = std::rc::Rc::new(
                                                    std::cell::RefCell::new(None::<Spawned<()>>),
                                                );
                                                if !media_entered.get_untracked() {
                                                    *media_task.borrow_mut() =
                                                        theme::schedule_enter_frame(move || {
                                                            media_entered.try_set(true);
                                                        });
                                                }
                                                let media_task_cleanup = media_task.clone();
                                                cleanup(move || {
                                                    if let Some(task) =
                                                        media_task_cleanup.borrow_mut().take()
                                                    {
                                                        task.cancel();
                                                    }
                                                });
                                                let img_box = view()
                                                    .w_full()
                                                    .h_full()
                                                    .items_center()
                                                    .justify_center()
                                                    .pointer_events(move || {
                                                        if props.has_zoom.get() {
                                                            PointerEvents::Auto
                                                        } else {
                                                            PointerEvents::BoxNone
                                                        }
                                                    })
                                                    .style_with(move |s| {
                                                        let z = zoom.get();
                                                        let tx = pan_x.get();
                                                        let ty = pan_y.get() + dismiss_y.get();
                                                        let base = if dragging.get() {
                                                            s.transition_none()
                                                        } else {
                                                            theme::transition_surface(
                                                                s,
                                                                theme::MotionSpec::MEDIUM,
                                                            )
                                                        };
                                                        base.opacity(if media_entered.get() {
                                                            1.0_f32
                                                        } else {
                                                            0.0_f32
                                                        })
                                                        .translate_x(px(tx))
                                                        .translate_y(px(ty))
                                                        .scale(z)
                                                    })
                                                    .child(
                                                        image(media.src.image)
                                                            .w_full()
                                                            .h_full()
                                                            .object_fit(ResizeMode::Contain)
                                                            .pointer_events(move || {
                                                                if props.has_zoom.get() {
                                                                    PointerEvents::Auto
                                                                } else {
                                                                    PointerEvents::BoxNone
                                                                }
                                                            })
                                                            .role(AccessibilityRole::Image)
                                                            .label(media.alt),
                                                    );
                                                if props.has_zoom.get() {
                                                    interaction::non_button_pointer_activate(
                                                        img_box,
                                                        || false,
                                                        move |press: &PressEvent| {
                                                            if props.has_zoom.get_untracked()
                                                                && press.clicks >= 2
                                                            {
                                                                toggle_zoom();
                                                            }
                                                        },
                                                    )
                                                    .into_element()
                                                } else {
                                                    img_box.into_element()
                                                }
                                            }
                                        })),
                                )
                                .child(when(
                                    move || count.get() > 1,
                                    move || {
                                        view()
                                            .rounded_full()
                                            .bg(AdaptiveColor::new(
                                                rgb(0).opacity(0.75),
                                                rgb(0).opacity(0.75),
                                            ))
                                            .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                            .child(
                                                crate::icon_button(
                                                    local("Next item", "下一项"),
                                                    NodeContent::new(|| {
                                                        crate::icon(move || {
                                                            if effective_rtl() {
                                                                "chevronLeft"
                                                            } else {
                                                                "chevronRight"
                                                            }
                                                        })
                                                        .size(IconSize::Sm)
                                                        .color(crate::IconColor::Inherit)
                                                    }),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Md)
                                                .is_disabled(move || !has_next.get())
                                                .on_click(move || step(1)),
                                            )
                                    },
                                )),
                        )
                        .child(when(
                            move || current.get().and_then(|m| m.caption).is_some(),
                            move || {
                                view()
                                    .z_index(1)
                                    .items_center()
                                    .pt(px(8.))
                                    .pointer_events(PointerEvents::BoxNone)
                                    .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                                    .child(dynamic(move || {
                                        current
                                            .get()
                                            .and_then(|m| m.caption)
                                            .map(|c| c.render(host, "caption"))
                                    }))
                            },
                        )),
                )
                .child(announcements.region())
        },
    )
}
